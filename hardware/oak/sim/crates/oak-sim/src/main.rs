mod elf;
mod platform;

use crate::platform::DataAccessTrace;
use elf::ElfImage;
use oak_verilator::Model;
use platform::{
    AddressSpace, BinaryInstructionMemory, HexInstructionMemory, InstructionMemory, Platform,
    VecDataMemory,
};
use std::{
    env,
    ffi::OsString,
    io::{self, Write},
    path::Path,
    time::{Duration, Instant},
};

const RESET_CYCLES: usize = 2;
const RAM_SIZE: usize = 16 * 1024 * 1024;
const TRACE_PATH: &str = "oak.vcd";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum UartMode {
    Dump,
    Stream,
    Quiet,
}

struct Config {
    program: OsString,
    uart: UartMode,
    trace: bool,
    instruction_trace: bool,
    speed: bool,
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
    let mut uart = UartMode::Dump;
    let mut trace = false;
    let mut instruction_trace = false;
    let mut speed = false;

    while let Some(argument) = args.next() {
        match argument.to_str() {
            Some("--uart") => {
                let mode = args
                    .next()
                    .ok_or_else(|| invalid_argument("--uart requires stream, dump, or quiet"))?;
                uart = match mode.to_str() {
                    Some("stream") => UartMode::Stream,
                    Some("dump") => UartMode::Dump,
                    Some("quiet") => UartMode::Quiet,
                    _ => {
                        return Err(invalid_argument(format!(
                            "invalid UART mode {mode:?}; expected stream, dump, or quiet"
                        )));
                    }
                };
            }
            Some("--trace") => trace = true,
            Some("--instruction-trace") => instruction_trace = true,
            Some("--speed") => speed = true,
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
        instruction_trace,
        speed,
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
        model.open_vcd(TRACE_PATH)?;
    }

    let simulation_started = Instant::now();

    model.reset(true);
    for _ in 0..RESET_CYCLES {
        platform.cycle_fast(&mut model)?;
    }
    assert_eq!(
        model.pc(),
        entry,
        "reset did not load the program entry point"
    );

    model.reset(false);

    let mut stdout = io::stdout().lock();

    let fast_simulation =
        !config.trace && !config.instruction_trace && config.uart != UartMode::Stream;

    let cycle_count = if fast_simulation {
        run_fast_simulation(&mut platform, &mut model, config.speed)?
    } else {
        run_slow_simulation(&mut platform, &mut model, &config, &mut stdout)?
    };

    let simulation_elapsed = simulation_started.elapsed();

    let cycles_per_second = cycle_count as f64 / simulation_elapsed.as_secs_f64();

    if config.trace {
        model.close_trace();
        eprintln!("wrote {TRACE_PATH}");
    }

    if config.uart == UartMode::Dump {
        stdout.write_all(&platform.into_data_memory().into_uart_output())?;
        stdout.flush()?;
    }

    eprintln!(
        "simulated {cycle_count} cycles in {:.3}s ({cycles_per_second:.0} cycles/sec)",
        simulation_elapsed.as_secs_f64()
    );

    Ok(())
}

fn run_fast_simulation(
    platform: &mut Platform<Box<dyn InstructionMemory>, AddressSpace<VecDataMemory>>,
    model: &mut Model,
    report_speed: bool,
) -> io::Result<u64> {
    let mut cycle_count = 0u64;
    let mut speed_reported_at = Instant::now();
    let mut speed_reported_cycles = 0u64;

    for _ in 0..=u32::MAX {
        platform.cycle_fast(model)?;
        cycle_count += 1;

        if report_speed
            && cycle_count.is_multiple_of(65_536)
            && speed_reported_at.elapsed() >= Duration::from_secs(1)
        {
            let elapsed = speed_reported_at.elapsed();
            let cycles = cycle_count - speed_reported_cycles;
            eprintln!(
                "core speed: {:.0} cycles/sec",
                cycles as f64 / elapsed.as_secs_f64()
            );
            speed_reported_at = Instant::now();
            speed_reported_cycles = cycle_count;
        }

        if let Some(code) = platform.exit_code() {
            eprintln!("simulation exited with code {code}");
            break;
        }
    }

    Ok(cycle_count)
}

fn run_slow_simulation(
    platform: &mut Platform<Box<dyn InstructionMemory>, AddressSpace<VecDataMemory>>,
    model: &mut Model,
    config: &Config,
    stdout: &mut impl Write,
) -> io::Result<u64> {
    let mut cycle_count = 0u64;
    let mut streamed_uart_bytes = 0;
    let mut speed_reported_at = Instant::now();
    let mut speed_reported_cycles = 0u64;
    let detailed_simulation = config.trace || config.instruction_trace;

    for _ in 0..=u32::MAX {
        let retired = if detailed_simulation {
            platform.cycle_with_retirement(model)?
        } else {
            platform.cycle_fast(model)?;
            None
        };
        cycle_count += 1;

        if config.speed
            && cycle_count.is_multiple_of(65_536)
            && speed_reported_at.elapsed() >= Duration::from_secs(1)
        {
            let elapsed = speed_reported_at.elapsed();
            let cycles = cycle_count - speed_reported_cycles;
            eprintln!(
                "core speed: {:.0} cycles/sec",
                cycles as f64 / elapsed.as_secs_f64()
            );
            speed_reported_at = Instant::now();
            speed_reported_cycles = cycle_count;
        }

        if config.uart == UartMode::Stream {
            let output = platform.data_memory().uart_output();
            if output.len() > streamed_uart_bytes {
                stdout.write_all(&output[streamed_uart_bytes..])?;
                stdout.flush()?;
                streamed_uart_bytes = output.len();
            }
        }

        if config.instruction_trace
            && let Some(retirement) = retired
        {
            let instruction = retirement.instruction;
            eprint!("0x{:08x}: 0x{:08x}", instruction.pc, instruction.word);
            match retirement.data_access {
                Some(DataAccessTrace::Read { address, data }) => {
                    eprint!("  read32 [0x{address:08x}] -> 0x{data:08x} ({data})");
                }
                Some(DataAccessTrace::ReadByte { address, data }) => {
                    eprint!("  read8 [0x{address:08x}] -> 0x{data:02x} ({data})");
                }
                Some(DataAccessTrace::ReadHalf { address, data }) => {
                    eprint!("  read16 [0x{address:08x}] -> 0x{data:04x} ({data})");
                }
                Some(DataAccessTrace::Write { address, data }) => {
                    eprint!("  write32 [0x{address:08x}] <- 0x{data:08x} ({data})");
                }
                Some(DataAccessTrace::WriteByte { address, data }) => {
                    eprint!("  write8 [0x{address:08x}] <- 0x{data:02x} ({data})");
                }
                Some(DataAccessTrace::WriteHalf { address, data }) => {
                    eprint!("  write16 [0x{address:08x}] <- 0x{data:04x} ({data})");
                }
                None => {}
            }
            eprintln!();
        }

        if (!detailed_simulation || retired.is_some())
            && let Some(code) = platform.exit_code()
        {
            eprintln!("simulation exited with code {code}");
            break;
        }
    }

    Ok(cycle_count)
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
            "--instruction-trace".into(),
            "--speed".into(),
            "hello.hex".into(),
        ])
        .unwrap();
        assert_eq!(config.uart, UartMode::Quiet);
        assert!(config.trace);
        assert!(config.instruction_trace);
        assert!(config.speed);
        assert_eq!(config.program, "hello.hex");

        let config = parse_args(["hello.hex".into(), "--uart".into(), "dump".into()]).unwrap();
        assert_eq!(config.uart, UartMode::Dump);
        assert!(!config.trace);
        assert!(!config.instruction_trace);
        assert!(!config.speed);

        let config = parse_args(["--uart".into(), "stream".into(), "hello.hex".into()]).unwrap();
        assert_eq!(config.uart, UartMode::Stream);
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
