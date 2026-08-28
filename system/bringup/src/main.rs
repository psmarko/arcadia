#![no_main]
#![no_std]

use core::{arch::naked_asm, panic::PanicInfo};

#[unsafe(naked)]
#[unsafe(no_mangle)]
pub extern "C" fn _gucci_morty() -> ! {
    naked_asm!("addi x2, x0, 2044", "call supreme_jerry");
}

static RICK: &str = "Adidas Rick\n";

#[unsafe(no_mangle)]
pub fn supreme_jerry() {
    ego::uart::put_str(RICK);

    let n = fibonacci(25);
    ego::uart::put_u32(n as u32);
    ego::uart::put_str("\n");

    if n == 75025 {
        ego::sim::exit(0);
    }

    ego::sim::exit(1);
}

pub fn fibonacci(n: u32) -> u32 {
    if n <= 1 {
        return n;
    }

    fibonacci(n - 1) + fibonacci(n - 2)
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    ego::sim::exit(99);
}
