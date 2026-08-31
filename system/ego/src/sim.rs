const SIM_EXIT: *mut u8 = 0x1100_0000 as *mut u8;

pub fn exit(code: u8) -> ! {
    unsafe { SIM_EXIT.write_volatile(code) };
    loop {}
}
