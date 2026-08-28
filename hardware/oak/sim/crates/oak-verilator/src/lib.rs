use std::{ffi::CString, io, path::Path, ptr::NonNull};

use oak_verilator_sys as sys;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InstructionRequest {
    pub address: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Instruction {
    pub pc: u32,
    pub word: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CoreFault {
    pub pc: u32,
    pub instruction: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DataRequest {
    Read { address: u32 },
    ReadByte { address: u32 },
    Write { address: u32, data: u32 },
    WriteByte { address: u32, data: u8 },
}

pub struct Model {
    raw: NonNull<sys::OakModel>,
}

impl Model {
    pub fn new() -> io::Result<Self> {
        let raw = NonNull::new(unsafe { sys::oak_model_new() })
            .ok_or_else(|| io::Error::other("failed to create Verilated Oak model"))?;
        Ok(Self { raw })
    }

    pub fn reset(&mut self, asserted: bool) {
        unsafe { sys::oak_model_reset(self.raw.as_ptr(), asserted.into()) };
    }

    pub fn set_reset_address(&mut self, address: u32) {
        unsafe { sys::oak_model_set_reset_address(self.raw.as_ptr(), address) };
    }

    pub fn pc(&self) -> u32 {
        unsafe { sys::oak_model_pc(self.raw.as_ptr()) }
    }

    pub fn instruction(&self) -> Option<Instruction> {
        let valid = unsafe { sys::oak_model_instruction_valid(self.raw.as_ptr()) } != 0;
        valid.then(|| Instruction {
            pc: unsafe { sys::oak_model_instruction_pc(self.raw.as_ptr()) },
            word: unsafe { sys::oak_model_instruction(self.raw.as_ptr()) },
        })
    }

    pub fn fault(&self) -> Option<CoreFault> {
        let faulted = unsafe { sys::oak_model_faulted(self.raw.as_ptr()) } != 0;
        faulted.then(|| CoreFault {
            pc: unsafe { sys::oak_model_fault_pc(self.raw.as_ptr()) },
            instruction: unsafe { sys::oak_model_fault_instruction(self.raw.as_ptr()) },
        })
    }

    pub fn instruction_request(&self) -> Option<InstructionRequest> {
        let valid = unsafe { sys::oak_model_instruction_request_valid(self.raw.as_ptr()) } != 0;
        valid.then(|| InstructionRequest {
            address: unsafe { sys::oak_model_instruction_request_address(self.raw.as_ptr()) },
        })
    }

    pub fn set_instruction_response(&mut self, instruction: Option<u32>) {
        let (valid, data) = instruction.map_or((0, 0), |data| (1, data));
        unsafe { sys::oak_model_set_instruction_response(self.raw.as_ptr(), valid, data) };
    }

    pub fn data_request(&self) -> Option<DataRequest> {
        let valid = unsafe { sys::oak_model_data_request_valid(self.raw.as_ptr()) } != 0;
        if !valid {
            return None;
        }

        let address = unsafe { sys::oak_model_data_request_address(self.raw.as_ptr()) };
        let read = unsafe { sys::oak_model_data_request_read(self.raw.as_ptr()) } != 0;
        let write = unsafe { sys::oak_model_data_request_write(self.raw.as_ptr()) } != 0;
        let byte = unsafe { sys::oak_model_data_request_byte(self.raw.as_ptr()) } != 0;

        match (read, write) {
            (true, false) => {
                if byte {
                    Some(DataRequest::ReadByte { address })
                } else {
                    Some(DataRequest::Read { address })
                }
            }
            (false, true) => {
                let data = unsafe { sys::oak_model_data_request_write_data(self.raw.as_ptr()) };
                if byte {
                    Some(DataRequest::WriteByte {
                        address,
                        data: data as u8,
                    })
                } else {
                    Some(DataRequest::Write { address, data })
                }
            }
            _ => None,
        }
    }

    pub fn set_data_response(&mut self, data: Option<u32>) {
        let (valid, data) = data.map_or((0, 0), |data| (1, data));
        unsafe { sys::oak_model_set_data_response(self.raw.as_ptr(), valid, data) };
    }

    /// Drive and evaluate one clock phase, dump an active trace, and advance
    /// simulation time by one unit.
    pub fn clock(&mut self, high: bool) {
        unsafe {
            sys::oak_model_clock(self.raw.as_ptr(), high.into());
            sys::oak_model_trace_dump(self.raw.as_ptr());
            sys::oak_model_time_inc(self.raw.as_ptr(), 1);
        }
    }

    pub fn open_vcd(&mut self, path: impl AsRef<Path>, depth: u32) -> io::Result<()> {
        let depth = i32::try_from(depth)
            .ok()
            .filter(|depth| *depth > 0)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid trace depth"))?;
        let path = CString::new(path.as_ref().to_string_lossy().as_bytes())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid trace path"))?;

        let opened = unsafe { sys::oak_model_trace_open(self.raw.as_ptr(), path.as_ptr(), depth) };
        if opened == 0 {
            Err(io::Error::other("failed to open VCD trace"))
        } else {
            Ok(())
        }
    }

    pub fn close_trace(&mut self) {
        unsafe { sys::oak_model_trace_close(self.raw.as_ptr()) };
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        unsafe {
            sys::oak_model_trace_dump(self.raw.as_ptr());
            sys::oak_model_trace_close(self.raw.as_ptr());
            sys::oak_model_free(self.raw.as_ptr());
        }
    }
}
