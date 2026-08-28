use std::{fs, io, path::Path};

use oak_verilator::{DataRequest, Instruction, Model};

pub const UART_TX_ADDRESS: u32 = 0x1000_0000;
pub const SIM_EXIT_ADDRESS: u32 = 0x1100_0000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DataAccessTrace {
    Read { address: u32, data: u32 },
    ReadByte { address: u32, data: u8 },
    Write { address: u32, data: u32 },
    WriteByte { address: u32, data: u8 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Retirement {
    pub instruction: Instruction,
    pub data_access: Option<DataAccessTrace>,
}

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
        Ok(Self {
            bytes: fs::read(path)?,
            base_address,
        })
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
        if !address.is_multiple_of(4) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("unaligned instruction address 0x{address:08x}"),
            ));
        }

        let Some(offset) = address.checked_sub(self.base_address) else {
            return Ok(None);
        };
        let offset = offset as usize;
        let end = offset.checked_add(4).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "instruction address overflow")
        })?;
        let Some(bytes) = self.bytes.get(offset..end) else {
            return Ok(None);
        };
        let bytes: [u8; 4] = bytes.try_into().unwrap();

        Ok(Some(u32::from_le_bytes(bytes)))
    }
}

pub struct HexInstructionMemory {
    words: Vec<u32>,
}

impl HexInstructionMemory {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        Self::parse(&fs::read_to_string(path)?)
    }

    fn parse(source: &str) -> io::Result<Self> {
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
        if !address.is_multiple_of(4) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("unaligned instruction address 0x{address:08x}"),
            ));
        }

        Ok(self.words.get(address as usize / 4).copied())
    }
}

pub trait DataMemory {
    fn read_word(&mut self, address: u32) -> io::Result<Option<u32>>;
    fn read_byte(&mut self, address: u32) -> io::Result<Option<u8>>;
    fn write_word(&mut self, address: u32, data: u32) -> io::Result<bool>;
    fn write_byte(&mut self, address: u32, data: u8) -> io::Result<bool>;

    fn exit_code(&self) -> Option<u8> {
        None
    }
}

pub struct VecDataMemory {
    bytes: Vec<u8>,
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

    fn word_range(&self, address: u32) -> io::Result<Option<std::ops::Range<usize>>> {
        if !address.is_multiple_of(4) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("unaligned data address 0x{address:08x}"),
            ));
        }

        let Some(offset) = address.checked_sub(self.base_address) else {
            return Ok(None);
        };
        let offset = offset as usize;
        let Some(end) = offset.checked_add(4) else {
            return Ok(None);
        };

        Ok((end <= self.bytes.len()).then_some(offset..end))
    }
}

impl DataMemory for VecDataMemory {
    fn read_word(&mut self, address: u32) -> io::Result<Option<u32>> {
        let Some(range) = self.word_range(address)? else {
            return Ok(None);
        };
        let bytes: [u8; 4] = self.bytes[range].try_into().unwrap();
        Ok(Some(u32::from_le_bytes(bytes)))
    }

    fn read_byte(&mut self, address: u32) -> io::Result<Option<u8>> {
        let Some(offset) = address.checked_sub(self.base_address) else {
            return Ok(None);
        };
        Ok(self.bytes.get(offset as usize).copied())
    }

    fn write_word(&mut self, address: u32, data: u32) -> io::Result<bool> {
        let Some(range) = self.word_range(address)? else {
            return Ok(false);
        };
        self.bytes[range].copy_from_slice(&data.to_le_bytes());
        Ok(true)
    }

    fn write_byte(&mut self, address: u32, data: u8) -> io::Result<bool> {
        let Some(offset) = address.checked_sub(self.base_address) else {
            return Ok(false);
        };
        let Some(byte) = self.bytes.get_mut(offset as usize) else {
            return Ok(false);
        };
        *byte = data;
        Ok(true)
    }
}

#[derive(Clone, Copy)]
enum MappedDevice {
    Uart,
    SimExit,
}

fn mapped_device(address: u32) -> Option<MappedDevice> {
    match address {
        UART_TX_ADDRESS => Some(MappedDevice::Uart),
        SIM_EXIT_ADDRESS => Some(MappedDevice::SimExit),
        _ => None,
    }
}

pub struct AddressSpace<D> {
    ram: D,
    uart_output: Vec<u8>,
    exit_code: Option<u8>,
}

impl<D> AddressSpace<D> {
    pub fn new(ram: D) -> Self {
        Self {
            ram,
            uart_output: Vec::new(),
            exit_code: None,
        }
    }

    pub fn into_uart_output(self) -> Vec<u8> {
        self.uart_output
    }
}

impl<D: DataMemory> DataMemory for AddressSpace<D> {
    fn read_word(&mut self, address: u32) -> io::Result<Option<u32>> {
        match mapped_device(address) {
            Some(MappedDevice::Uart) => Ok(None),
            _ => self.ram.read_word(address),
        }
    }

    fn read_byte(&mut self, address: u32) -> io::Result<Option<u8>> {
        match mapped_device(address) {
            Some(MappedDevice::Uart) => Ok(None),
            _ => self.ram.read_byte(address),
        }
    }

    fn write_word(&mut self, address: u32, data: u32) -> io::Result<bool> {
        match mapped_device(address) {
            Some(MappedDevice::Uart) => self.uart_output.push(data as u8),
            Some(MappedDevice::SimExit) => self.exit_code = Some(data as u8),
            None => return self.ram.write_word(address, data),
        }
        Ok(true)
    }

    fn write_byte(&mut self, address: u32, data: u8) -> io::Result<bool> {
        match mapped_device(address) {
            Some(MappedDevice::Uart) => self.uart_output.push(data),
            Some(MappedDevice::SimExit) => self.exit_code = Some(data),
            None => return self.ram.write_byte(address, data),
        }
        Ok(true)
    }

    fn exit_code(&self) -> Option<u8> {
        self.exit_code
    }
}

pub struct Platform<I, D> {
    instruction_memory: I,
    data_memory: D,
    pending_data_access: Option<DataAccessTrace>,
}

impl<I: InstructionMemory, D: DataMemory> Platform<I, D> {
    pub fn new(instruction_memory: I, data_memory: D) -> Self {
        Self {
            instruction_memory,
            data_memory,
            pending_data_access: None,
        }
    }

    pub fn into_data_memory(self) -> D {
        self.data_memory
    }

    pub fn exit_code(&self) -> Option<u8> {
        self.data_memory.exit_code()
    }

    pub fn cycle(&mut self, model: &mut Model) -> io::Result<()> {
        self.cycle_with_retirement(model).map(drop)
    }

    pub fn cycle_with_retirement(&mut self, model: &mut Model) -> io::Result<Option<Retirement>> {
        model.clock(false);

        let response = model
            .instruction_request()
            .map(|request| self.instruction_memory.read_instruction(request.address))
            .transpose()?
            .flatten();
        model.set_instruction_response(response);

        let instruction = model.instruction();
        let data_request = model.data_request();
        let (data_response, data_access) = match data_request {
            Some(DataRequest::Read { address }) => {
                let data = self.data_memory.read_word(address)?;
                (
                    data,
                    data.map(|data| DataAccessTrace::Read { address, data }),
                )
            }
            Some(DataRequest::ReadByte { address }) => {
                let data = self.data_memory.read_byte(address)?;
                (
                    data.map(u32::from),
                    data.map(|data| DataAccessTrace::ReadByte { address, data }),
                )
            }
            Some(DataRequest::Write { address, data }) => {
                let written = self.data_memory.write_word(address, data)?;
                (
                    written.then_some(0),
                    written.then_some(DataAccessTrace::Write { address, data }),
                )
            }
            Some(DataRequest::WriteByte { address, data }) => {
                let written = self.data_memory.write_byte(address, data)?;
                (
                    written.then_some(0),
                    written.then_some(DataAccessTrace::WriteByte { address, data }),
                )
            }
            None => (None, None),
        };
        model.set_data_response(data_response);

        if data_access.is_some() {
            self.pending_data_access = data_access;
        }

        let retired = instruction
            .filter(|_| data_request.is_none()) // core doesn't retire data instruction in same cycle
            .map(|instruction| Retirement {
                instruction,
                data_access: self.pending_data_access.take(),
            });

        model.clock(true);
        if let Some(fault) = model.fault() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "illegal instruction 0x{:08x} at pc 0x{:08x}",
                    fault.instruction, fault.pc
                ),
            ));
        }
        Ok(retired)
    }
}

#[cfg(test)]
mod tests {
    use oak_verilator::Model;

    use super::{
        AddressSpace, BinaryInstructionMemory, DataMemory, HexInstructionMemory, InstructionMemory,
        Platform, SIM_EXIT_ADDRESS, UART_TX_ADDRESS, VecDataMemory,
    };

    use std::io::ErrorKind;

    fn run_program<D: DataMemory>(
        source: &str,
        data_memory: D,
        cycles: usize,
    ) -> Platform<HexInstructionMemory, D> {
        let instructions = HexInstructionMemory::parse(source).unwrap();
        let mut platform = Platform::new(instructions, data_memory);
        let mut model = Model::new().unwrap();

        model.reset(true);
        for _ in 0..2 {
            platform.cycle(&mut model).unwrap();
        }
        model.reset(false);
        for _ in 0..cycles {
            platform.cycle(&mut model).unwrap();
        }

        platform
    }

    #[test]
    fn reads_little_endian_binary_at_its_base_address() {
        let memory = BinaryInstructionMemory::from_bytes(
            vec![0x13, 0x00, 0x00, 0x00, 0x93, 0x00, 0x10, 0x00],
            0x8000_0000,
        );

        assert_eq!(
            memory.read_instruction(0x8000_0000).unwrap(),
            Some(0x0000_0013)
        );
        assert_eq!(
            memory.read_instruction(0x8000_0004).unwrap(),
            Some(0x0010_0093)
        );
        assert_eq!(memory.read_instruction(0x7fff_fffc).unwrap(), None);
        assert_eq!(memory.read_instruction(0x8000_0008).unwrap(), None);
    }

    #[test]
    fn executes_from_a_nonzero_reset_address() {
        let instructions = BinaryInstructionMemory::from_bytes(
            vec![0x93, 0x00, 0x70, 0x00, 0x23, 0x20, 0x10, 0x00],
            0x20,
        );
        let mut platform = Platform::new(instructions, VecDataMemory::new(4, 0));
        let mut model = Model::new().unwrap();
        model.set_reset_address(0x20);

        model.reset(true);
        for _ in 0..2 {
            platform.cycle(&mut model).unwrap();
        }
        assert_eq!(model.pc(), 0x20);

        model.reset(false);
        for _ in 0..6 {
            platform.cycle(&mut model).unwrap();
        }

        assert_eq!(platform.data_memory.read_word(0).unwrap(), Some(7));
    }

    #[test]
    fn reports_each_retired_instruction_once() {
        let instructions = HexInstructionMemory::parse(
            "00100093\n\
             00108093\n\
             00102023\n\
             00002103\n",
        )
        .unwrap();
        let mut platform = Platform::new(instructions, VecDataMemory::new(4, 0));
        let mut model = Model::new().unwrap();

        model.reset(true);
        for _ in 0..2 {
            platform.cycle(&mut model).unwrap();
        }
        model.reset(false);

        let retired: Vec<_> = (0..10)
            .filter_map(|_| platform.cycle_with_retirement(&mut model).unwrap())
            .collect();
        let pcs: Vec<_> = retired
            .iter()
            .map(|retirement| retirement.instruction.pc)
            .collect();
        let words: Vec<_> = retired
            .iter()
            .map(|retirement| retirement.instruction.word)
            .collect();

        assert_eq!(pcs, [0, 4, 8, 12]);
        assert_eq!(words, [0x0010_0093, 0x0010_8093, 0x0010_2023, 0x0000_2103]);
        assert_eq!(
            retired[2].data_access,
            Some(super::DataAccessTrace::Write {
                address: 0,
                data: 2,
            })
        );
        assert_eq!(
            retired[3].data_access,
            Some(super::DataAccessTrace::Read {
                address: 0,
                data: 2,
            })
        );
    }

    #[test]
    fn parses_and_addresses_words() {
        let memory = HexInstructionMemory::parse(
            "00000013 # nop\n\
             0x0010_0093 // addi x1, x0, 1\n",
        )
        .unwrap();

        assert_eq!(memory.read_instruction(0).unwrap(), Some(0x0000_0013));
        assert_eq!(memory.read_instruction(4).unwrap(), Some(0x0010_0093));
        assert!(memory.read_instruction(2).is_err());
        assert_eq!(memory.read_instruction(8).unwrap(), None);
    }

    #[test]
    fn executes_checked_in_programs() {
        let mut fibonacci = run_program(
            include_str!("../../../../tests/programs/fibonacci.hex"),
            AddressSpace::new(VecDataMemory::new(8, 0)),
            20,
        );
        assert_eq!(fibonacci.data_memory.ram.read_word(0).unwrap(), Some(8));
        assert_eq!(fibonacci.data_memory.ram.read_word(4).unwrap(), Some(13));
        assert_eq!(fibonacci.exit_code(), Some(0));

        let mut jal = run_program(
            include_str!("../../../../tests/programs/jal-forward.hex"),
            AddressSpace::new(VecDataMemory::new(8, 0)),
            16,
        );
        assert_eq!(jal.data_memory.ram.read_word(0).unwrap(), Some(4));
        assert_eq!(jal.data_memory.ram.read_word(4).unwrap(), Some(7));
        assert_eq!(jal.exit_code(), Some(0));
    }

    #[test]
    fn rejects_illegal_instruction_encodings() {
        let cases = [("unknown opcode", "ffffffff\n")];

        for (name, source) in cases {
            let instructions = HexInstructionMemory::parse(source).unwrap();
            let mut platform = Platform::new(instructions, VecDataMemory::new(4, 0));
            let mut model = Model::new().unwrap();
            model.reset(true);
            platform.cycle(&mut model).unwrap();
            model.reset(false);

            let error = (0..3)
                .find_map(|_| platform.cycle(&mut model).err())
                .unwrap_or_else(|| panic!("{name} did not fault"));
            assert_eq!(error.kind(), ErrorKind::InvalidData, "{name}");
        }
    }

    #[test]
    fn reads_and_writes_little_endian_data_words() {
        let mut memory = VecDataMemory::from_bytes(vec![0; 8], 0x1000);

        assert!(memory.write_word(0x1000, 0x1234_5678).unwrap());
        assert_eq!(memory.read_word(0x1000).unwrap(), Some(0x1234_5678));
        assert_eq!(&memory.bytes[..4], &[0x78, 0x56, 0x34, 0x12]);
        assert!(!memory.write_word(0x1008, 0).unwrap());
        assert_eq!(memory.read_word(0x0ffc).unwrap(), None);
        assert!(memory.read_word(0x1002).is_err());
    }

    #[test]
    fn writes_individual_data_bytes() {
        let mut memory = VecDataMemory::from_bytes(vec![0x78, 0x56, 0x34, 0x12], 0x1000);

        assert!(memory.write_byte(0x1001, 0xab).unwrap());
        assert_eq!(memory.read_word(0x1000).unwrap(), Some(0x1234_ab78));
        assert!(!memory.write_byte(0x0fff, 0).unwrap());
        assert!(!memory.write_byte(0x1004, 0).unwrap());
    }

    #[test]
    fn uart_uses_exact_address_decoding() {
        let mut memory = AddressSpace::new(VecDataMemory::new(4, 0));

        assert!(!memory.write_byte(UART_TX_ADDRESS + 1, b'X').unwrap());
        assert_eq!(memory.read_word(UART_TX_ADDRESS).unwrap(), None);
        assert!(memory.uart_output.is_empty());
    }

    #[test]
    fn sim_exit_captures_byte_and_word_writes() {
        let mut memory = AddressSpace::new(VecDataMemory::new(4, 0));

        assert_eq!(memory.exit_code(), None);
        assert!(memory.write_byte(SIM_EXIT_ADDRESS, 7).unwrap());
        assert_eq!(memory.exit_code(), Some(7));
        assert!(memory.write_word(SIM_EXIT_ADDRESS, 0x1234_5609).unwrap());
        assert_eq!(memory.exit_code(), Some(9));
    }

    #[test]
    fn executes_auipc_relative_to_the_instruction_pc() {
        let mut platform = run_program(
            "00000013\n\
             12345097\n\
             00102023\n",
            VecDataMemory::new(4, 0),
            6,
        );

        assert_eq!(
            platform.data_memory.read_word(0).unwrap(),
            Some(0x1234_5004)
        );
    }

    #[test]
    fn executes_jalr_and_writes_the_return_address() {
        let mut platform = run_program(
            "01000093\n\
             001082e7\n\
             06300113\n\
             00000013\n\
             00502023\n",
            VecDataMemory::new(4, 0),
            10,
        );

        assert_eq!(platform.data_memory.read_word(0).unwrap(), Some(8));
    }

    #[test]
    fn executes_load_store_width_and_alignment_semantics() {
        let mut platform = run_program(
            "00002083\n\
             00102223\n\
             00104103\n\
             00202423\n\
             07a00193\n\
             003006a3\n",
            VecDataMemory::from_bytes(
                vec![0x78, 0xfe, 0x34, 0x12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                0,
            ),
            16,
        );

        assert_eq!(
            platform.data_memory.read_word(4).unwrap(),
            Some(0x1234_fe78)
        );
        assert_eq!(platform.data_memory.read_word(8).unwrap(), Some(0xfe));
        assert_eq!(
            platform.data_memory.read_word(12).unwrap(),
            Some(0x0000_7a00)
        );
    }

    #[test]
    fn executes_branch_conditions() {
        let cases = [
            (
                "blt signed",
                "fff00093\n00100113\n0020c463\n06300193\n00302023\n",
                0,
            ),
            (
                "bge signed",
                "00100093\nfff00113\n0020d463\n06300193\n00302023\n",
                0,
            ),
            (
                "bge signed false",
                "fff00093\n00100113\n0020d463\n06300193\n00302023\n",
                99,
            ),
            (
                "bltu unsigned",
                "00100093\nfff00113\n0020e463\n06300193\n00302023\n",
                0,
            ),
            (
                "bltu unsigned false",
                "fff00093\n00100113\n0020e463\n06300193\n00302023\n",
                99,
            ),
            (
                "bgeu unsigned",
                "fff00093\n00100113\n0020f463\n06300193\n00302023\n",
                0,
            ),
            (
                "bne",
                "00100093\n00200113\n00209463\n06300193\n00302023\n",
                0,
            ),
            (
                "beq",
                "00100093\n00100113\n00208463\n06300193\n00302023\n",
                0,
            ),
            (
                "beq false",
                "00100093\n00200113\n00208463\n06300193\n00302023\n",
                99,
            ),
            (
                "fall-through executes once",
                "00100093\n00200113\n00208463\n00118193\n00302023\n",
                1,
            ),
        ];

        for (name, source, expected) in cases {
            let data_memory = VecDataMemory::from_bytes(vec![0xef, 0xbe, 0xad, 0xde], 0);
            let mut platform = run_program(source, data_memory, 10);
            assert_eq!(
                platform.data_memory.read_word(0).unwrap(),
                Some(expected),
                "{name}"
            );
        }
    }

    #[test]
    fn executes_arithmetic_and_immediate_edges() {
        let mut platform = run_program(
            "00700013\n\
             abcde0b7\n\
             00102023\n\
             80000137\n\
             00415193\n\
             00302223\n\
             fff00213\n\
             80027293\n\
             00502423\n\
             00001337\n\
             fff33393\n\
             00702623\n\
             fff00413\n\
             00100493\n\
             00942533\n\
             0084a5b3\n\
             00a02823\n\
             00b02a23\n\
             40848633\n\
             009476b3\n\
             00946733\n\
             009447b3\n\
             00c02c23\n\
             00d02e23\n\
             02e02023\n\
             02f02223\n\
             00943833\n\
             0084b8b3\n\
             03002423\n\
             03102623\n\
             80044913\n\
             7ff4c993\n\
             03202823\n\
             03302a23\n\
             01f49a13\n\
             00441a93\n\
             03402c23\n\
             03502e23\n\
             00849b33\n\
             00941bb3\n\
             05602023\n\
             05702223\n\
             00945c33\n\
             0084dcb3\n\
             05802423\n\
             05902623\n\
             8004ed13\n\
             7ff0ed93\n\
             05a02823\n\
             05b02a23\n",
            VecDataMemory::new(88, 0),
            88,
        );

        let expected = [
            0xabcd_e000,
            0x0800_0000,
            0xffff_f800,
            1,
            1,
            0,
            2,
            1,
            0xffff_ffff,
            0xffff_fffe,
            0,
            1,
            0x0000_07ff,
            0x0000_07fe,
            0x8000_0000,
            0xffff_fff0,
            0x8000_0000,
            0xffff_fffe,
            0x7fff_ffff,
            0,
            0xffff_f801,
            0xabcd_e7ff,
        ];
        for (index, expected) in expected.into_iter().enumerate() {
            assert_eq!(
                platform.data_memory.read_word((index * 4) as u32).unwrap(),
                Some(expected),
                "result word {index}"
            );
        }
    }

    #[test]
    fn executes_byte_and_word_stores_to_the_uart() {
        let data_memory = AddressSpace::new(VecDataMemory::new(4, 0));
        let platform = run_program(
            "100000b7\n\
             04f00113\n\
             00208023\n\
             04b00113\n\
             0020a023\n",
            data_memory,
            12,
        );

        assert_eq!(platform.data_memory.uart_output, b"OK");
    }
}
