use super::memory::{DataMemory, require_alignment};
use crate::platform::framebuffer::{self, FrameBuffer};
use std::io;

pub const UART_TX_ADDRESS: u32 = 0x1000_0000;
pub const SIM_EXIT_ADDRESS: u32 = 0x1100_0000;
pub const TIMER_ADDRESS: u32 = 0x1200_0000;
pub const FRAMEBUFFER_ADDRESS: u32 = 0x2000_0000;

#[derive(Clone, Copy)]
enum MappedDevice {
    Uart,
    SimExit,
    Timer,
    FrameBuffer(usize),
}

fn mapped_device(address: u32) -> Option<MappedDevice> {
    const FRAMEBUFFER_END: u32 = FRAMEBUFFER_ADDRESS + framebuffer::SIZE as u32;

    match address {
        UART_TX_ADDRESS => Some(MappedDevice::Uart),
        SIM_EXIT_ADDRESS => Some(MappedDevice::SimExit),
        TIMER_ADDRESS => Some(MappedDevice::Timer),
        FRAMEBUFFER_ADDRESS..FRAMEBUFFER_END => Some(MappedDevice::FrameBuffer(
            (address - FRAMEBUFFER_ADDRESS) as usize,
        )),
        _ => None,
    }
}

pub struct AddressSpace<D> {
    pub ram: D,
    uart_output: Vec<u8>,
    exit_code: Option<u8>,
    framebuffer: FrameBuffer,
    timer_cycles: u32,
}

impl<D> AddressSpace<D> {
    pub fn new(ram: D) -> Self {
        Self {
            ram,
            uart_output: Vec::new(),
            exit_code: None,
            framebuffer: FrameBuffer::new(),
            timer_cycles: 0,
        }
    }

    pub fn into_uart_output(self) -> Vec<u8> {
        self.uart_output
    }

    pub fn uart_output(&self) -> &[u8] {
        &self.uart_output
    }
}

impl<D: DataMemory> DataMemory for AddressSpace<D> {
    fn read_word(&mut self, address: u32) -> io::Result<Option<u32>> {
        match mapped_device(address) {
            Some(MappedDevice::FrameBuffer(offset)) => {
                require_alignment(address, 4)?;
                Ok(self.framebuffer.read_word(offset))
            }
            Some(MappedDevice::Timer) => Ok(Some(self.timer_cycles)),
            Some(MappedDevice::Uart | MappedDevice::SimExit) => Ok(None),
            None => self.ram.read_word(address),
        }
    }

    fn read_byte(&mut self, address: u32) -> io::Result<Option<u8>> {
        match mapped_device(address) {
            Some(MappedDevice::FrameBuffer(offset)) => Ok(self.framebuffer.read_byte(offset)),
            Some(MappedDevice::Uart | MappedDevice::SimExit | MappedDevice::Timer) => Ok(None),
            None => self.ram.read_byte(address),
        }
    }

    fn read_half(&mut self, address: u32) -> io::Result<Option<u16>> {
        require_alignment(address, 2)?;
        match mapped_device(address) {
            Some(MappedDevice::FrameBuffer(offset)) => Ok(self.framebuffer.read_half(offset)),
            Some(MappedDevice::Uart | MappedDevice::SimExit | MappedDevice::Timer) => Ok(None),
            None => self.ram.read_half(address),
        }
    }

    fn write_word(&mut self, address: u32, data: u32) -> io::Result<bool> {
        match mapped_device(address) {
            Some(MappedDevice::Uart) => self.uart_output.push(data as u8),
            Some(MappedDevice::SimExit) => self.exit_code = Some(data as u8),
            Some(MappedDevice::Timer) => return Ok(false),
            Some(MappedDevice::FrameBuffer(offset)) => {
                require_alignment(address, 4)?;
                return Ok(self.framebuffer.write_word(offset, data));
            }
            None => return self.ram.write_word(address, data),
        }
        Ok(true)
    }

    fn write_byte(&mut self, address: u32, data: u8) -> io::Result<bool> {
        match mapped_device(address) {
            Some(MappedDevice::Uart) => self.uart_output.push(data),
            Some(MappedDevice::SimExit) => self.exit_code = Some(data),
            Some(MappedDevice::Timer) => return Ok(false),
            Some(MappedDevice::FrameBuffer(offset)) => {
                return Ok(self.framebuffer.write_byte(offset, data));
            }
            None => return self.ram.write_byte(address, data),
        }
        Ok(true)
    }

    fn write_half(&mut self, address: u32, data: u16) -> io::Result<bool> {
        require_alignment(address, 2)?;
        match mapped_device(address) {
            Some(MappedDevice::Uart) => self.uart_output.push(data as u8),
            Some(MappedDevice::SimExit) => self.exit_code = Some(data as u8),
            Some(MappedDevice::Timer) => return Ok(false),
            Some(MappedDevice::FrameBuffer(offset)) => {
                return Ok(self.framebuffer.write_half(offset, data));
            }
            None => return self.ram.write_half(address, data),
        }
        Ok(true)
    }

    fn exit_code(&self) -> Option<u8> {
        self.exit_code
    }

    fn update(&mut self) -> io::Result<()> {
        self.timer_cycles = self.timer_cycles.wrapping_add(1);
        self.framebuffer.update()?;
        self.ram.update()
    }
}
