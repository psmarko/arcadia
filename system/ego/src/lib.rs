#![no_std]
pub mod uart {
    const UART_TX: *mut u8 = 0x1000_0000 as *mut u8;

    pub fn put(byte: &u8) {
        unsafe { UART_TX.write_volatile(*byte) };
    }

    pub fn put_str(str: &str) {
        for b in str.bytes() {
            put(&b);
        }
    }
}

pub mod sim {
    const SIM_EXIT: *mut u8 = 0x1100_0000 as *mut u8;

    pub fn exit(code: u8) -> ! {
        unsafe { SIM_EXIT.write_volatile(code) };
        loop {}
    }
}
