mod elf;
mod platform;

use std::{
    env,
    ffi::OsString,
    io::{self, Write},
    path::Path,
    time::Instant,
};

use elf::ElfImage;
use oak_verilator::Model;
use platform::{
    AddressSpace, BinaryInstructionMemory, HexInstructionMemory, InstructionMemory, Platform,
    VecDataMemory,
};

const RESET_CYCLES: usize = 2;
const RAM_SIZE: usize = 64 * 1024;
const TRACE_PATH: &str = "oak.vcd";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum UartMode {
    Stdout,
    Quiet,
}

struct Config {
    program: OsString,
    uart: UartMode,
    trace: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ProgramFormat {
    Elf,
    Binary,
    Hex,
}

fn program_format(path: &Path) -> ProgramFormat {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some(extension) if extension.eq_ignore_ascii_case("bin") => ProgramFormat::Binary,
        Some(extension) if extension.eq_ignore_ascii_case("hex") => ProgramFormat::Hex,
        _ => ProgramFormat::Elf,
    }
}

fn parse_args(args: impl IntoIterator<Item = OsString>) -> io::Result<Config> {
    let mut args = args.into_iter();
    let mut program = None;
    let mut uart = UartMode::Stdout;
    let mut trace = false;

    while let Some(argument) = args.next() {
        match argument.to_str() {
            Some("--uart") => {
                let mode = args
                    .next()
                    .ok_or_else(|| invalid_argument("--uart requires stdout or quiet"))?;
                uart = match mode.to_str() {
                    Some("stdout") => UartMode::Stdout,
                    Some("quiet") => UartMode::Quiet,
                    _ => {
                        return Err(invalid_argument(format!(
                            "invalid UART mode {mode:?}; expected stdout or quiet"
                        )));
                    }
                };
            }
            Some("--trace") => trace = true,
            Some(option) if option.starts_with('-') => {
                return Err(invalid_argument(format!("unknown option {option:?}")));
            }
            _ if program.is_some() => {
                return Err(invalid_argument("only one program path may be specified"));
            }
            _ => program = Some(argument),
        }
    }

    Ok(Config {
        program: program.ok_or_else(|| invalid_argument("program path is required"))?,
        uart,
        trace,
    })
}

fn invalid_argument(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn load_program(path: &Path) -> io::Result<(Box<dyn InstructionMemory>, VecDataMemory, u32)> {
    Ok(match program_format(path) {
        ProgramFormat::Elf => {
            let image = ElfImage::open(path, RAM_SIZE)?;
            let entry = image.entry();
            let instructions = BinaryInstructionMemory::from_bytes(image.memory().to_vec(), 0);
            let ram = VecDataMemory::from_bytes(image.into_memory(), 0);
            (Box::new(instructions), ram, entry)
        }
        ProgramFormat::Binary => (
            Box::new(BinaryInstructionMemory::open(path, 0)?),
            VecDataMemory::new(RAM_SIZE, 0),
            0,
        ),
        ProgramFormat::Hex => (
            Box::new(HexInstructionMemory::open(path)?),
            VecDataMemory::new(RAM_SIZE, 0),
            0,
        ),
    })
}

fn main() -> io::Result<()> {
    let config = parse_args(env::args_os().skip(1))?;
    let (instruction_memory, ram, entry) = load_program(Path::new(&config.program))?;
    let data_memory = AddressSpace::new(ram);
    let mut platform = Platform::new(instruction_memory, data_memory);
    let mut model = Model::new()?;
    model.set_reset_address(entry);
    if config.trace {
        model.open_vcd(TRACE_PATH, 1)?;
    }

    let simulation_started = Instant::now();

    model.reset(true);
    for _ in 0..RESET_CYCLES {
        platform.cycle(&mut model)?;
    }
    assert_eq!(
        model.pc(),
        entry,
        "reset did not load the program entry point"
    );

    model.reset(false);
    let mut cycle_count = 0u64;
    for _ in 0..=u32::MAX {
        platform.cycle(&mut model)?;
        cycle_count += 1;

        if let Some(code) = platform.exit_code() {
            eprintln!("simulation exited with code {code}");
            break;
        }
    }

    let simulation_elapsed = simulation_started.elapsed();
    let cycles_per_second = cycle_count as f64 / simulation_elapsed.as_secs_f64();
    if config.trace {
        model.close_trace();
        eprintln!("wrote {TRACE_PATH}");
    }

    let uart_output = platform.into_data_memory().into_uart_output();
    if config.uart == UartMode::Stdout {
        let mut stdout = io::stdout().lock();
        stdout.write_all(&uart_output)?;
        stdout.flush()?;
    }

    eprintln!(
        "simulated {cycle_count} cycles in {:.3}s ({cycles_per_second:.0} cycles/sec)",
        simulation_elapsed.as_secs_f64()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{UartMode, parse_args};

    #[test]
    fn parses_uart_modes_and_program_path() {
        let config = parse_args([
            "--uart".into(),
            "quiet".into(),
            "--trace".into(),
            "hello.hex".into(),
        ])
        .unwrap();
        assert_eq!(config.uart, UartMode::Quiet);
        assert!(config.trace);
        assert_eq!(config.program, "hello.hex");

        let config = parse_args(["hello.hex".into(), "--uart".into(), "stdout".into()]).unwrap();
        assert_eq!(config.uart, UartMode::Stdout);
        assert!(!config.trace);
    }

    #[test]
    fn rejects_invalid_arguments() {
        assert!(parse_args([]).is_err());
        assert!(parse_args(["--uart".into()]).is_err());
        assert!(parse_args(["--uart".into(), "file".into()]).is_err());
        assert!(parse_args(["--unknown".into()]).is_err());
        assert!(parse_args(["one.hex".into(), "two.hex".into()]).is_err());
    }
}
