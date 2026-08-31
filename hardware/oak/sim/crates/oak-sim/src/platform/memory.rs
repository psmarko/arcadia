use std::{fs, io, ops::Range, path::Path};

pub fn require_alignment(address: u32, alignment: u32) -> io::Result<()> {
    if address.is_multiple_of(alignment) {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("unaligned address 0x{address:08x}"),
        ))
    }
}

// instruction memory
pub trait InstructionMemory {
    fn read_instruction(&self, address: u32) -> io::Result<Option<u32>>;
}

impl<T: InstructionMemory + ?Sized> InstructionMemory for Box<T> {
    fn read_instruction(&self, address: u32) -> io::Result<Option<u32>> {
        (**self).read_instruction(address)
    }
}

pub struct BinaryInstructionMemory {
    bytes: Vec<u8>,
    base_address: u32,
}

impl BinaryInstructionMemory {
    pub fn open(path: impl AsRef<Path>, base_address: u32) -> io::Result<Self> {
        Ok(Self::from_bytes(fs::read(path)?, base_address))
    }

    pub fn from_bytes(bytes: Vec<u8>, base_address: u32) -> Self {
        Self {
            bytes,
            base_address,
        }
    }
}

impl InstructionMemory for BinaryInstructionMemory {
    fn read_instruction(&self, address: u32) -> io::Result<Option<u32>> {
        require_alignment(address, 4)?;

        Ok(address
            .checked_sub(self.base_address)
            .and_then(|offset| self.bytes.get(offset as usize..offset as usize + 4))
            .map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap())))
    }
}

pub struct HexInstructionMemory {
    words: Vec<u32>,
}

impl HexInstructionMemory {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        Self::parse(&fs::read_to_string(path)?)
    }

    pub fn parse(source: &str) -> io::Result<Self> {
        let mut words = Vec::new();
        for (line_index, line) in source.lines().enumerate() {
            let word = line
                .split("//")
                .next()
                .unwrap()
                .split('#')
                .next()
                .unwrap()
                .trim();
            if word.is_empty() {
                continue;
            }
            let word = word.strip_prefix("0x").unwrap_or(word).replace('_', "");
            let value = u32::from_str_radix(&word, 16).map_err(|error| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("invalid hex word on line {}: {error}", line_index + 1),
                )
            })?;
            words.push(value);
        }
        Ok(Self { words })
    }
}

impl InstructionMemory for HexInstructionMemory {
    fn read_instruction(&self, address: u32) -> io::Result<Option<u32>> {
        require_alignment(address, 4)?;
        Ok(self.words.get(address as usize / 4).copied())
    }
}

// data memory
pub trait DataMemory {
    fn read_word(&mut self, address: u32) -> io::Result<Option<u32>>;
    fn read_byte(&mut self, address: u32) -> io::Result<Option<u8>>;
    fn read_half(&mut self, address: u32) -> io::Result<Option<u16>>;
    fn write_word(&mut self, address: u32, data: u32) -> io::Result<bool>;
    fn write_byte(&mut self, address: u32, data: u8) -> io::Result<bool>;
    fn write_half(&mut self, address: u32, data: u16) -> io::Result<bool>;

    fn exit_code(&self) -> Option<u8> {
        None
    }

    fn update(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub struct VecDataMemory {
    pub bytes: Vec<u8>,
    base_address: u32,
}

impl VecDataMemory {
    pub fn new(size: usize, base_address: u32) -> Self {
        Self::from_bytes(vec![0; size], base_address)
    }

    pub fn from_bytes(bytes: Vec<u8>, base_address: u32) -> Self {
        Self {
            bytes,
            base_address,
        }
    }

    fn range(&self, address: u32, size: usize) -> Option<Range<usize>> {
        let offset = address.checked_sub(self.base_address)? as usize;
        let end = offset.checked_add(size)?;
        (end <= self.bytes.len()).then_some(offset..end)
    }
}

impl DataMemory for VecDataMemory {
    fn read_word(&mut self, address: u32) -> io::Result<Option<u32>> {
        let Some(range) = self.range(address, 4) else {
            return Ok(None);
        };
        Ok(Some(u32::from_le_bytes(
            self.bytes[range].try_into().unwrap(),
        )))
    }

    fn read_byte(&mut self, address: u32) -> io::Result<Option<u8>> {
        Ok(self.range(address, 1).map(|range| self.bytes[range.start]))
    }

    fn read_half(&mut self, address: u32) -> io::Result<Option<u16>> {
        require_alignment(address, 2)?;
        let Some(range) = self.range(address, 2) else {
            return Ok(None);
        };
        Ok(Some(u16::from_le_bytes(
            self.bytes[range].try_into().unwrap(),
        )))
    }

    fn write_word(&mut self, address: u32, data: u32) -> io::Result<bool> {
        let Some(range) = self.range(address, 4) else {
            return Ok(false);
        };
        self.bytes[range].copy_from_slice(&data.to_le_bytes());
        Ok(true)
    }

    fn write_byte(&mut self, address: u32, data: u8) -> io::Result<bool> {
        let Some(range) = self.range(address, 1) else {
            return Ok(false);
        };
        self.bytes[range.start] = data;
        Ok(true)
    }

    fn write_half(&mut self, address: u32, data: u16) -> io::Result<bool> {
        require_alignment(address, 2)?;
        let Some(range) = self.range(address, 2) else {
            return Ok(false);
        };
        self.bytes[range].copy_from_slice(&data.to_le_bytes());
        Ok(true)
    }
}
