use minifb::{Scale, Window, WindowOptions};
use std::{
    io,
    time::{Duration, Instant},
};

pub const WIDTH: usize = 320;
pub const HEIGHT: usize = 200;
pub const SIZE: usize = WIDTH * HEIGHT * 4;
const FRAME_INTERVAL: Duration = Duration::from_micros(16_667);
const POLL_CYCLES: u16 = 4096;

pub struct FrameBuffer {
    pixels: Vec<u32>,
    window: Option<Window>,
    dirty: bool,
    closed: bool,
    last_presented: Instant,
    poll_cycles: u16,
}

impl FrameBuffer {
    pub fn new() -> Self {
        Self {
            pixels: vec![0; WIDTH * HEIGHT],
            window: None,
            dirty: false,
            closed: false,
            last_presented: Instant::now(),
            poll_cycles: 0,
        }
    }

    pub fn read_word(&self, offset: usize) -> Option<u32> {
        self.pixels.get(offset / 4).copied()
    }

    pub fn read_byte(&self, offset: usize) -> Option<u8> {
        let pixel = self.pixels.get(offset / 4)?;
        Some(pixel.to_le_bytes()[offset % 4])
    }

    pub fn read_half(&self, offset: usize) -> Option<u16> {
        let bytes = [self.read_byte(offset)?, self.read_byte(offset + 1)?];
        Some(u16::from_le_bytes(bytes))
    }

    pub fn write_word(&mut self, offset: usize, data: u32) -> bool {
        let Some(pixel) = self.pixels.get_mut(offset / 4) else {
            return false;
        };
        *pixel = data;
        self.dirty = true;
        true
    }

    pub fn write_byte(&mut self, offset: usize, data: u8) -> bool {
        let Some(pixel) = self.pixels.get_mut(offset / 4) else {
            return false;
        };
        let mut bytes = pixel.to_le_bytes();
        bytes[offset % 4] = data;
        *pixel = u32::from_le_bytes(bytes);
        self.dirty = true;
        true
    }

    pub fn write_half(&mut self, offset: usize, data: u16) -> bool {
        let bytes = data.to_le_bytes();
        self.write_byte(offset, bytes[0]) && self.write_byte(offset + 1, bytes[1])
    }

    pub fn update(&mut self) -> io::Result<()> {
        self.poll_cycles += 1;

        if self.poll_cycles < POLL_CYCLES {
            return Ok(());
        }

        self.poll_cycles = 0;

        if self.closed
            || (!self.dirty && self.window.is_none())
            || self.last_presented.elapsed() < FRAME_INTERVAL
        {
            return Ok(());
        }

        self.present()
    }

    fn present(&mut self) -> io::Result<()> {
        if self.window.is_none() {
            self.window = Some(
                Window::new(
                    "arcadia",
                    WIDTH,
                    HEIGHT,
                    WindowOptions {
                        scale: Scale::X2,
                        ..Default::default()
                    },
                )
                .map_err(io::Error::other)?,
            );
        }

        let window = self.window.as_mut().unwrap();

        if !window.is_open() {
            self.window = None;
            self.closed = true;
            return Ok(());
        }

        window
            .update_with_buffer(&self.pixels, WIDTH, HEIGHT)
            .map_err(io::Error::other)?;

        self.dirty = false;
        self.last_presented = Instant::now();
        Ok(())
    }
}
