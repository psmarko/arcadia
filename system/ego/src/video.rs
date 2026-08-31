pub const WIDTH: usize = 320;
pub const HEIGHT: usize = 200;
pub const PIXEL_COUNT: usize = WIDTH * HEIGHT;

const FRAME_BUFFER: *mut u32 = 0x2000_0000 as *mut u32;

pub fn write_frame_0rgb(pixels: &[u32]) -> bool {
    if pixels.len() != PIXEL_COUNT {
        return false;
    }

    for (offset, &color) in pixels.iter().enumerate() {
        unsafe { FRAME_BUFFER.add(offset).write_volatile(color) };
    }
    true
}

pub fn write_frame_rgba8888(pixels: &[u8]) -> bool {
    if pixels.len() != PIXEL_COUNT * 4 {
        return false;
    }

    for (offset, pixel) in pixels.chunks_exact(4).enumerate() {
        let color = ((pixel[0] as u32) << 16) | ((pixel[1] as u32) << 8) | pixel[2] as u32;
        unsafe { FRAME_BUFFER.add(offset).write_volatile(color) };
    }

    true
}
