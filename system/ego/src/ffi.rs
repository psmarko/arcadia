// uart
#[unsafe(no_mangle)]
pub extern "C" fn ego_uart_put(byte: u8) {
    crate::uart::put(byte);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ego_uart_put_str(mut ptr: *const u8) {
    if ptr.is_null() {
        return;
    }

    loop {
        let byte = unsafe { ptr.read() };

        if byte == 0 {
            break;
        }

        crate::uart::put(byte);
        ptr = unsafe { ptr.add(1) };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ego_uart_put_u32(value: u32) {
    crate::uart::put_u32(value);
}

// sim
#[unsafe(no_mangle)]
pub extern "C" fn ego_sim_exit(code: u8) -> ! {
    crate::sim::exit(code)
}

// timer
#[unsafe(no_mangle)]
pub extern "C" fn ego_timer_cycles() -> u32 {
    crate::timer::cycles()
}

// alloc
#[unsafe(no_mangle)]
pub extern "C" fn ego_alloc_alloc(size: usize) -> *mut u8 {
    unsafe { crate::alloc::alloc(size) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn ego_alloc_free(pointer: *mut u8) {
    unsafe { crate::alloc::free(pointer) };
}
