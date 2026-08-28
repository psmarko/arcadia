#![no_std]
pub mod uart {
    const UART_TX: *mut u8 = 0x1000_0000 as *mut u8;

    pub fn put(byte: u8) {
        unsafe { UART_TX.write_volatile(byte) };
    }

    pub fn put_str(str: &str) {
        for b in str.bytes() {
            put(b);
        }
    }

    pub fn put_u32(mut n: u32) {
        if n == 0 {
            put(b'0');
            return;
        }

        let mut buf = [0u8; 10];
        let mut i = buf.len();

        while n != 0 {
            i -= 1;
            buf[i] = b'0' + (n % 10) as u8;
            n /= 10;
        }

        for &byte in &buf[i..] {
            put(byte);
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
