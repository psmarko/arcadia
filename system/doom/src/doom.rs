unsafe extern "C" {
    fn doom_arcadia_setup();

    fn doom_init(argc: i32, argv: *mut *mut u8, flags: i32);
    fn doom_update();

    fn doom_get_framebuffer(channels: i32) -> *const u8;
}

pub struct Doom {
    _private: (),
}

impl Doom {
    pub fn init(flags: i32) -> Self {
        unsafe {
            doom_arcadia_setup();
            doom_init(0, core::ptr::null_mut(), flags);
        }

        Self { _private: () }
    }

    pub fn update(&mut self) {
        unsafe { doom_update() }
    }

    pub fn frame_buffer(&mut self, channels: i32) -> &[u8] {
        unsafe {
            core::slice::from_raw_parts(
                doom_get_framebuffer(channels),
                320 * 200 * channels as usize,
            )
        }
    }
}
