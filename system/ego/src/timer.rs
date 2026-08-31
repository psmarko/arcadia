const CYCLES: *const u32 = 0x1200_0000 as *const u32;

pub fn cycles() -> u32 {
    unsafe { CYCLES.read_volatile() }
}
