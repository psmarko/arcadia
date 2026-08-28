use ::elf::{
    ElfBytes,
    abi::{EM_RISCV, ET_EXEC, PF_X, PT_LOAD},
    endian::LittleEndian,
    file::Class,
};
use std::{fs, io, path::Path};

pub struct ElfImage {
    entry: u32,
    memory: Vec<u8>,
}

impl ElfImage {
    pub fn open(path: impl AsRef<Path>, memory_size: usize) -> io::Result<Self> {
        Self::parse(&fs::read(path)?, memory_size)
    }

    pub fn entry(&self) -> u32 {
        self.entry
    }

    pub fn memory(&self) -> &[u8] {
        &self.memory
    }

    pub fn into_memory(self) -> Vec<u8> {
        self.memory
    }

    fn parse(file: &[u8], memory_size: usize) -> io::Result<Self> {
        let elf = ElfBytes::<LittleEndian>::minimal_parse(file).map_err(parse_error)?;

        if elf.ehdr.class != Class::ELF32 {
            return invalid("ELF must use the 32-bit class");
        }
        if elf.ehdr.e_type != ET_EXEC {
            return invalid("ELF must be an executable image");
        }
        if elf.ehdr.e_machine != EM_RISCV {
            return invalid("ELF machine must be RISC-V");
        }
        if elf.ehdr.version != 1 {
            return invalid("unsupported ELF version");
        }

        let entry = u32::try_from(elf.ehdr.e_entry)
            .map_err(|_| invalid_error("ELF entry point exceeds 32-bit address space"))?;
        if !entry.is_multiple_of(4) {
            return invalid("ELF entry point is not 4-byte aligned");
        }

        let mut memory = vec![0; memory_size];
        let mut load_count = 0usize;
        let mut entry_is_executable = false;

        let segments = elf
            .segments()
            .ok_or_else(|| invalid_error("ELF has no program headers"))?;
        for segment in segments.iter() {
            if segment.p_type != PT_LOAD {
                continue;
            }

            load_count += 1;
            if segment.p_filesz > segment.p_memsz {
                return invalid("loadable segment file size exceeds its memory size");
            }
            if segment.p_paddr != segment.p_vaddr {
                return invalid("loadable segment physical and virtual addresses differ");
            }

            let address = usize::try_from(segment.p_paddr)
                .map_err(|_| invalid_error("segment address does not fit the host"))?;
            let segment_memory_size = usize::try_from(segment.p_memsz)
                .map_err(|_| invalid_error("segment memory size does not fit the host"))?;
            let destination = checked_range(
                memory.len(),
                address,
                segment_memory_size,
                "loadable segment memory range",
            )?;
            let segment_data = elf.segment_data(&segment).map_err(parse_error)?;

            memory[destination.clone()].fill(0);
            memory[destination.start..destination.start + segment_data.len()]
                .copy_from_slice(segment_data);

            let segment_end = segment
                .p_vaddr
                .checked_add(segment.p_memsz)
                .ok_or_else(|| invalid_error("loadable segment address overflows"))?;
            let entry = u64::from(entry);
            if segment.p_flags & PF_X != 0 && entry >= segment.p_vaddr && entry < segment_end {
                entry_is_executable = true;
            }
        }

        if load_count == 0 {
            return invalid("ELF has no loadable segments");
        }
        if !entry_is_executable {
            return invalid("ELF entry point is not in an executable loadable segment");
        }

        Ok(Self { entry, memory })
    }
}

fn checked_range(
    length: usize,
    offset: usize,
    size: usize,
    description: &str,
) -> io::Result<std::ops::Range<usize>> {
    let end = offset
        .checked_add(size)
        .ok_or_else(|| invalid_error(format!("{description} overflows")))?;
    if end > length {
        return invalid(format!("{description} is out of bounds"));
    }
    Ok(offset..end)
}

fn invalid<T>(message: impl Into<String>) -> io::Result<T> {
    Err(invalid_error(message))
}

fn invalid_error(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn parse_error(error: ::elf::ParseError) -> io::Error {
    invalid_error(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::ElfImage;

    fn executable(segment: &[u8], memory_size: u32, entry: u32) -> Vec<u8> {
        let mut elf = vec![0; 0x100 + segment.len()];
        elf[0..4].copy_from_slice(b"\x7fELF");
        elf[4] = 1;
        elf[5] = 1;
        elf[6] = 1;
        elf[16..18].copy_from_slice(&2u16.to_le_bytes());
        elf[18..20].copy_from_slice(&243u16.to_le_bytes());
        elf[20..24].copy_from_slice(&1u32.to_le_bytes());
        elf[24..28].copy_from_slice(&entry.to_le_bytes());
        elf[28..32].copy_from_slice(&52u32.to_le_bytes());
        elf[40..42].copy_from_slice(&52u16.to_le_bytes());
        elf[42..44].copy_from_slice(&32u16.to_le_bytes());
        elf[44..46].copy_from_slice(&1u16.to_le_bytes());

        let program = 52;
        elf[program..program + 4].copy_from_slice(&1u32.to_le_bytes());
        elf[program + 4..program + 8].copy_from_slice(&0x100u32.to_le_bytes());
        elf[program + 8..program + 12].copy_from_slice(&0x20u32.to_le_bytes());
        elf[program + 12..program + 16].copy_from_slice(&0x20u32.to_le_bytes());
        elf[program + 16..program + 20].copy_from_slice(&(segment.len() as u32).to_le_bytes());
        elf[program + 20..program + 24].copy_from_slice(&memory_size.to_le_bytes());
        elf[program + 24..program + 28].copy_from_slice(&5u32.to_le_bytes());
        elf[program + 28..program + 32].copy_from_slice(&4u32.to_le_bytes());
        elf[0x100..].copy_from_slice(segment);
        elf
    }

    #[test]
    fn loads_segments_and_zero_fills_bss() {
        let image = ElfImage::parse(&executable(&[1, 2, 3, 4], 8, 0x20), 0x100).unwrap();

        assert_eq!(image.entry(), 0x20);
        assert_eq!(&image.memory()[0x20..0x28], &[1, 2, 3, 4, 0, 0, 0, 0]);
    }

    #[test]
    fn rejects_wrong_architecture_and_truncated_segments() {
        let mut wrong_arch = executable(&[1, 2, 3, 4], 4, 0x20);
        wrong_arch[18..20].copy_from_slice(&62u16.to_le_bytes());
        assert!(ElfImage::parse(&wrong_arch, 0x100).is_err());

        let mut truncated = executable(&[1, 2, 3, 4], 4, 0x20);
        truncated.truncate(0x102);
        assert!(ElfImage::parse(&truncated, 0x100).is_err());
    }

    #[test]
    fn rejects_segments_outside_ram_and_non_executable_entries() {
        let outside_ram = executable(&[1, 2, 3, 4], 0x100, 0x20);
        assert!(ElfImage::parse(&outside_ram, 0x40).is_err());

        let mut non_executable = executable(&[1, 2, 3, 4], 4, 0x20);
        non_executable[52 + 24..52 + 28].copy_from_slice(&4u32.to_le_bytes());
        assert!(ElfImage::parse(&non_executable, 0x100).is_err());
    }
}
