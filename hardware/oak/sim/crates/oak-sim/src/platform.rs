mod address_space;
mod framebuffer;
mod memory;

pub use address_space::AddressSpace;
#[cfg(test)]
use address_space::{FRAMEBUFFER_ADDRESS, SIM_EXIT_ADDRESS, TIMER_ADDRESS, UART_TX_ADDRESS};
#[cfg(test)]
use framebuffer::SIZE as FRAMEBUFFER_SIZE;
pub use memory::{
    BinaryInstructionMemory, DataMemory, HexInstructionMemory, InstructionMemory, VecDataMemory,
};
use oak_verilator::{DataRequest, Instruction, Model};
use std::io;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DataAccessTrace {
    Read { address: u32, data: u32 },
    ReadByte { address: u32, data: u8 },
    ReadHalf { address: u32, data: u16 },
    Write { address: u32, data: u32 },
    WriteByte { address: u32, data: u8 },
    WriteHalf { address: u32, data: u16 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Retirement {
    pub instruction: Instruction,
    pub data_access: Option<DataAccessTrace>,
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

    pub fn data_memory(&self) -> &D {
        &self.data_memory
    }

    pub fn exit_code(&self) -> Option<u8> {
        self.data_memory.exit_code()
    }

    pub fn cycle_fast(&mut self, model: &mut Model) -> io::Result<()> {
        model.clock(false);
        let response = model
            .instruction_request()
            .map(|request| self.instruction_memory.read_instruction(request.address))
            .transpose()?
            .flatten();
        let data_response = match model.data_request() {
            Some(DataRequest::Read { address }) => self.data_memory.read_word(address)?,
            Some(DataRequest::ReadByte { address }) => {
                self.data_memory.read_byte(address)?.map(u32::from)
            }
            Some(DataRequest::ReadByteSigned { address }) => self
                .data_memory
                .read_byte(address)?
                .map(|data| i32::from(data as i8) as u32),
            Some(DataRequest::ReadHalf { address }) => self
                .data_memory
                .read_half(address)?
                .map(|data| i32::from(data as i16) as u32),
            Some(DataRequest::ReadHalfUnsigned { address }) => {
                self.data_memory.read_half(address)?.map(u32::from)
            }
            Some(DataRequest::Write { address, data }) => {
                self.data_memory.write_word(address, data)?.then_some(0)
            }
            Some(DataRequest::WriteByte { address, data }) => {
                self.data_memory.write_byte(address, data)?.then_some(0)
            }
            Some(DataRequest::WriteHalf { address, data }) => {
                self.data_memory.write_half(address, data)?.then_some(0)
            }
            None => None,
        };
        model.set_instruction_response(response);
        model.set_data_response(data_response);
        model.clock(true);
        let fault = model.fault();
        self.complete_cycle(fault)
    }

    pub fn cycle_with_retirement(&mut self, model: &mut Model) -> io::Result<Option<Retirement>> {
        model.clock(false);
        let response = model
            .instruction_request()
            .map(|request| self.instruction_memory.read_instruction(request.address))
            .transpose()?
            .flatten();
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
            Some(DataRequest::ReadByteSigned { address }) => {
                let data = self.data_memory.read_byte(address)?;
                (
                    data.map(|data| i32::from(data as i8) as u32),
                    data.map(|data| DataAccessTrace::ReadByte { address, data }),
                )
            }
            Some(DataRequest::ReadHalf { address }) => {
                let data = self.data_memory.read_half(address)?;
                (
                    data.map(|data| i32::from(data as i16) as u32),
                    data.map(|data| DataAccessTrace::ReadHalf { address, data }),
                )
            }
            Some(DataRequest::ReadHalfUnsigned { address }) => {
                let data = self.data_memory.read_half(address)?;
                (
                    data.map(u32::from),
                    data.map(|data| DataAccessTrace::ReadHalf { address, data }),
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
            Some(DataRequest::WriteHalf { address, data }) => {
                let written = self.data_memory.write_half(address, data)?;
                (
                    written.then_some(0),
                    written.then_some(DataAccessTrace::WriteHalf { address, data }),
                )
            }
            None => (None, None),
        };
        if data_access.is_some() {
            self.pending_data_access = data_access;
        }

        let retired = instruction
            .filter(|_| data_request.is_none()) // core doesn't retire data instruction in same cycle
            .map(|instruction| Retirement {
                instruction,
                data_access: self.pending_data_access.take(),
            });

        model.set_instruction_response(response);
        model.set_data_response(data_response);
        model.clock(true);
        let fault = model.fault();
        self.complete_cycle(fault)?;
        Ok(retired)
    }

    fn complete_cycle(&mut self, fault: Option<oak_verilator::CoreFault>) -> io::Result<()> {
        self.data_memory.update()?;
        if let Some(fault) = fault {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "illegal instruction 0x{:08x} at pc 0x{:08x}",
                    fault.instruction, fault.pc
                ),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
