use std::alloc::{GlobalAlloc, Layout};

use crate::utils::allocator::Allocator;

/// Grows and shrinks one block across the small and large sizes.
#[test]
fn a_block_keeps_its_bytes_at_every_size() {
    let sizes = [
        100,
        (1 << 20) - 1,
        1 << 20,
        (1 << 20) + 1,
        9_000_001,
        9_000_000,
        3 << 20,
        5000,
        2 << 20,
        64,
    ];
    let byte = |i: usize| (i % 251) as u8;
    let layout = |size| Layout::from_size_align(size, 8).unwrap();
    // SAFETY: each layout matches the block's current size, and every access
    // stays inside it.
    unsafe {
        let mut size = sizes[0];
        let mut block = Allocator.alloc(layout(size));
        for next in sizes {
            assert!(!block.is_null());
            let bytes = std::slice::from_raw_parts_mut(block, size);
            bytes.iter_mut().enumerate().for_each(|(i, b)| *b = byte(i));
            block = Allocator.realloc(block, layout(size), next);
            let kept = std::slice::from_raw_parts(block, size.min(next));
            assert!(kept.iter().enumerate().all(|(i, b)| *b == byte(i)));
            size = next;
        }
        Allocator.dealloc(block, layout(size));
    }
}

#[test]
fn zeroed_blocks_are_zero() {
    for size in [1000, 3 << 20] {
        let layout = Layout::from_size_align(size, 16).unwrap();
        // SAFETY: the block is `size` bytes, all of them set by the allocator.
        unsafe {
            let block = Allocator.alloc_zeroed(layout);
            assert!(
                std::slice::from_raw_parts(block, size)
                    .iter()
                    .all(|b| *b == 0)
            );
            Allocator.dealloc(block, layout);
        }
    }
}
