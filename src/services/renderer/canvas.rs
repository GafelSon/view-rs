//! Puts triangles into a strip of the picture.

use std::ops::Range;

use super::{
    spans::Spans,
    surface::Surface,
    triangle::{Triangle, cover},
};
use crate::models::{Part, Texture, Vec3};

/// A strip of the picture, with its columns and rows in the view.
pub struct Canvas<'a> {
    columns: Range<usize>,
    pub rows: Range<usize>,
    pixels: &'a mut [[u8; 4]],
    /// How near the last drawing of each pixel was.
    depth: &'a mut [f32],
}

impl<'a> Canvas<'a> {
    /// `depth` may hold anything, and must be at least as long as the strip.
    pub fn new(
        columns: Range<usize>,
        top: usize,
        strip: &'a mut [u8],
        depth: &'a mut [f32],
    ) -> Self {
        let pixels = strip.as_chunks_mut().0;
        depth.fill(f32::NEG_INFINITY);
        Self {
            rows: top..top + pixels.len() / columns.len(),
            columns,
            pixels,
            depth,
        }
    }

    /// Draws one triangle of `part`, whose corners are at `points` in the view.
    pub fn draw(
        &mut self,
        part: &Part,
        texture: Option<&Texture>,
        corners: [u32; 3],
        points: [Vec3; 3],
    ) {
        let rows = cover(&points, 1, &self.rows);
        let columns = cover(&points, 0, &self.columns);
        if rows.is_empty() || columns.is_empty() {
            return;
        }
        let Some(triangle) = Triangle::new(points) else {
            return;
        };
        let surface = Surface::new(part, texture, corners, triangle.shade);
        let spans = Spans::new(&triangle, columns);
        for y in rows {
            let middle = y as f32 + 0.5;
            let row = (y - self.rows.start) * self.columns.len();
            for x in spans.row(middle) {
                let Some(weights) = triangle.weights(x as f32 + 0.5, middle) else {
                    continue;
                };
                let depth = triangle.depth(weights);
                let at = row + x - self.columns.start;
                if depth > self.depth[at] {
                    self.depth[at] = depth;
                    self.pixels[at] = surface.color(weights);
                }
            }
        }
    }
}
