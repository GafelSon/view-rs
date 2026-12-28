//! What the renderer hands over.

use std::ops::Range;

/// Clear, so what is behind the picture shows, whatever the theme.
pub const BACKGROUND: [u8; 4] = [0; 4]; // BGRA

/// A BGRA picture of part of the view. The rest of the view is empty.
pub struct Picture {
    pub left: usize,
    pub top: usize,
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

impl Picture {
    /// An empty picture of these columns and rows of the view.
    pub(crate) fn new(columns: &Range<usize>, rows: &Range<usize>) -> Self {
        Self {
            left: columns.start,
            top: rows.start,
            width: columns.len(),
            height: rows.len(),
            pixels: BACKGROUND.repeat(columns.len() * rows.len()),
        }
    }
}
