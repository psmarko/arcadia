unsafe extern "C" {
    static __heap_start: u8;
    static __heap_end: u8;
}

struct BlockHeader {
    size: usize, // total block size, including header
    next: *mut BlockHeader,
}

static mut HEAD: *mut BlockHeader = core::ptr::null_mut();

pub unsafe fn init() {
    let start = &raw const __heap_start;
    let end = &raw const __heap_end;

    let size = (end as usize) - (start as usize);

    let block = start as *mut BlockHeader;

    unsafe {
        block.write(BlockHeader {
            size,
            next: core::ptr::null_mut(),
        });

        HEAD = block;
    }
}

const ALIGN: usize = 8;
const _: () = assert!(size_of::<BlockHeader>() % ALIGN == 0);

pub unsafe fn alloc(size: usize) -> *mut u8 {
    let payload_size = size.next_multiple_of(ALIGN);
    let allocation_size = size_of::<BlockHeader>() + payload_size;

    let mut previous: *mut BlockHeader = core::ptr::null_mut();
    let mut current = unsafe { HEAD };

    while !current.is_null() {
        let block_size = unsafe { (*current).size };

        if block_size >= allocation_size {
            let remaining = block_size - allocation_size;

            if remaining >= size_of::<BlockHeader>() + ALIGN {
                // we're splitting the block
                let next =
                    unsafe { ((current as *mut u8).add(allocation_size)) as *mut BlockHeader };

                unsafe {
                    next.write(BlockHeader {
                        size: remaining,
                        next: (*current).next,
                    });

                    if previous.is_null() {
                        HEAD = next;
                    } else {
                        (*previous).next = next;
                    }

                    (*current).size = allocation_size;
                }
            } else {
                // not able to split it
                unsafe {
                    if previous.is_null() {
                        HEAD = (*current).next;
                    } else {
                        (*previous).next = (*current).next;
                    }
                }
            }

            return unsafe { (current as *mut u8).add(size_of::<BlockHeader>()) };
        }

        previous = current;
        current = unsafe { (*current).next };
    }

    core::ptr::null_mut()
}

pub unsafe fn free(ptr: *mut u8) {
    if ptr.is_null() {
        return;
    }

    let block = unsafe { ptr.sub(size_of::<BlockHeader>()) as *mut BlockHeader };

    let mut previous: *mut BlockHeader = core::ptr::null_mut();
    let mut current = unsafe { HEAD };

    while !current.is_null() && (current as usize) < (block as usize) {
        previous = current;
        current = unsafe { (*current).next };
    }

    unsafe {
        (*block).next = current;

        if previous.is_null() {
            HEAD = block;
        } else {
            (*previous).next = block;
        }
    }

    // merge with current
    if !current.is_null()
        && unsafe { (block as *mut u8).add((*block).size) == (current as *mut u8) }
    {
        unsafe {
            (*block).size += (*current).size;
            (*block).next = (*current).next;
        }
    }

    // merge with previous
    if !previous.is_null()
        && unsafe { (previous as *mut u8).add((*previous).size) == (block as *mut u8) }
    {
        unsafe {
            (*previous).size += (*block).size;
            (*previous).next = (*block).next;
        }
    }
}
