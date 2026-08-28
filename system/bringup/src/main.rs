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

    if fibbonacci(25) == 75025 {
        ego::sim::exit(0);
    }

    ego::sim::exit(1);
}

pub fn fibbonacci(n: i32) -> i32 {
    if n <= 1 {
        return n;
    }

    return fibbonacci(n - 1) + fibbonacci(n - 2);
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    ego::sim::exit(99);
}
