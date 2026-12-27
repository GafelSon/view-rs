//! Returns large blocks to the system as soon as they are freed.
//!
//! The macOS allocator keeps them for later. After opening a file that is as
//! much memory as the file and its decoded textures took, never used again.

use std::alloc::{GlobalAlloc, Layout, System};

use super::pages;

const LARGE: usize = 1 << 20;

/// Maps large blocks directly and leaves the rest to the system allocator.
pub struct Allocator;

/// Depends on the layout alone, so a block is freed the way it was made.
fn is_large(layout: Layout) -> bool {
    layout.size() >= LARGE && layout.align() <= 4096
}

// SAFETY: `is_large` sends each block to the same allocator for its whole
// life. Mapped blocks are page-aligned, zeroed and at least `size` bytes long.
unsafe impl GlobalAlloc for Allocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if is_large(layout) {
            pages::map(layout.size())
        } else {
            unsafe { System.alloc(layout) }
        }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if is_large(layout) {
            pages::map(layout.size()) // new pages are zero
        } else {
            unsafe { System.alloc_zeroed(layout) }
        }
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        if is_large(layout) {
            unsafe { pages::unmap(block, layout.size()) };
        } else {
            unsafe { System.dealloc(block, layout) }
        }
    }

    unsafe fn realloc(&self, block: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: the caller promises that `size` makes a valid layout, and
        // that `layout` is the block's own.
        unsafe {
            let wanted = Layout::from_size_align_unchecked(size, layout.align());
            match (is_large(layout), is_large(wanted)) {
                (false, false) => return System.realloc(block, layout, size),
                (true, true) if pages::shrink(block, layout.size(), size) => return block,
                _ => {}
            }
            let moved = self.alloc(wanted);
            if !moved.is_null() {
                moved.copy_from_nonoverlapping(block, layout.size().min(size));
                self.dealloc(block, layout);
            }
            moved
        }
    }
}
