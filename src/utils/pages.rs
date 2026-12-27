//! Memory straight from the system, in whole pages.

/// The largest page size of any Mac.
const PAGE: usize = 1 << 14;

/// The length of the mapping behind a block of `size` bytes.
fn length(size: usize) -> usize {
    // A block is at most `isize::MAX` bytes, so this cannot overflow.
    size.next_multiple_of(PAGE)
}

/// A block of zeroed bytes that starts on a page. Null if there is no memory left.
pub fn map(size: usize) -> *mut u8 {
    // SAFETY: a new private mapping touches no existing memory.
    let block = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            length(size),
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_PRIVATE | libc::MAP_ANON,
            -1,
            0,
        )
    };
    if block == libc::MAP_FAILED {
        std::ptr::null_mut()
    } else {
        block.cast()
    }
}

/// Gives a block back.
///
/// # Safety
/// `block` must come from `map`, have `size` bytes now, and not be used again.
pub unsafe fn unmap(block: *mut u8, size: usize) {
    unsafe { libc::munmap(block.cast(), length(size)) };
}

/// Gives back the pages past `size`. Returns false, changing nothing, if the
/// block would have to grow.
///
/// # Safety
/// `block` must come from `map` and have `old` bytes now. `size` must not be zero.
pub unsafe fn shrink(block: *mut u8, old: usize, size: usize) -> bool {
    let (old, new) = (length(old), length(size));
    if new < old {
        unsafe { libc::munmap(block.add(new).cast(), old - new) };
    }
    new <= old
}
