#![no_std]
#![no_main]

use core::arch::naked_asm;
use core::panic::PanicInfo;

mod doom;

#[used]
#[unsafe(link_section = ".doom_wad")]
static DOOM1_WAD: [u8; include_bytes!("../vendor/PureDoom/doom1.wad").len()] =
    *include_bytes!("../vendor/PureDoom/doom1.wad");

#[unsafe(naked)]
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    naked_asm!("lui sp, 0x1000", "call doom_main",);
}

#[unsafe(no_mangle)]
pub unsafe fn doom_main() -> ! {
    unsafe { ego::alloc::init() };
    let mut doom = doom::Doom::init(0);

    loop {
        doom.update();

        let frame = doom.frame_buffer(4);
        ego::video::write_frame_rgba8888(frame);
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    ego::sim::exit(99);
}
