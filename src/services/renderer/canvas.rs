//! Puts triangles into a strip of the picture.

use std::ops::Range;

use super::{
    projection::Lens,
    spans::Spans,
    surface::Surface,
    triangle::{Triangle, cover},
};
use crate::models::{Part, Shine, Texture, Vec3};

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

    /// Colors every pixel anew, and keeps how near what was drawn there is.
    pub fn paper(&mut self, color: impl Fn(usize, usize) -> [u8; 4]) {
        let width = self.columns.len();
        for (i, pixel) in self.pixels.iter_mut().enumerate() {
            *pixel = color(i % width, self.rows.start + i / width);
        }
    }

    /// Draws one triangle of `part`, whose corners are at `points` in the view.
    pub fn draw(
        &mut self,
        part: &Part,
        texture: Option<&Texture>,
        corners: [u32; 3],
        points: [Vec3; 3],
        lens: Option<Lens>,
        light: &Shine,
    ) {
        let rows = cover(&points, 1, &self.rows);
        let columns = cover(&points, 0, &self.columns);
        if rows.is_empty() || columns.is_empty() {
            return;
        }
        // Light falls on the shape as it is, not as perspective shows it.
        let shape = lens.map_or(points, |lens| points.map(|p| lens.flat(p)));
        let Some(triangle) = Triangle::new(points, shape, light) else {
            return;
        };
        let surface = Surface::new(part, texture, corners, triangle.shade);
        let spans = Spans::new(&triangle, columns);
        let nearness = lens.map(|lens| points.map(|p| lens.nearness(p)));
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
                    // In perspective, colors crowd toward the far side.
                    let weights = match nearness {
                        Some(near) => {
                            let w: Vec3 = std::array::from_fn(|i| weights[i] * near[i]);
                            let sum = w[0] + w[1] + w[2];
                            w.map(|w| w / sum)
                        }
                        None => weights,
                    };
                    self.pixels[at] = surface.color(weights);
                }
            }
        }
    }

    /// Draws a line one pixel wide, where nothing nearer has been drawn. Its
    /// last byte says how strong it is.
    pub fn line(&mut self, [a, b]: [Vec3; 2], color: [u8; 4]) {
        let d: Vec3 = std::array::from_fn(|i| b[i] - a[i]);
        // Only the part inside this strip is walked, however long the line is.
        let (mut from, mut to) = (0.0_f32, 1.0_f32);
        for (axis, within) in [&self.columns, &self.rows].into_iter().enumerate() {
            let [low, high] = [within.start, within.end].map(|v| (v as f32 - a[axis]) / d[axis]);
            // A line along the other axis gives infinities, which keep all or nothing.
            from = from.max(low.min(high));
            to = to.min(low.max(high));
        }
        // One step a pixel, counted from `a`, so that strips agree.
        let steps = d[0].abs().max(d[1].abs()).ceil().max(1.0);
        for step in (from * steps).ceil() as usize..=(to * steps).floor().max(0.0) as usize {
            let t = step as f32 / steps;
            if t > to {
                break;
            }
            let [x, y, depth]: Vec3 = std::array::from_fn(|i| a[i] + d[i] * t);
            let (x, y) = (x.floor() as isize, y.floor() as isize);
            let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else {
                continue;
            };
            if !self.columns.contains(&x) || !self.rows.contains(&y) {
                continue;
            }
            let at = (y - self.rows.start) * self.columns.len() + x - self.columns.start;
            if depth > self.depth[at] {
                self.depth[at] = depth;
                let under = &mut self.pixels[at];
                if under[3] == u8::MAX {
                    let strength = u16::from(color[3]);
                    for i in 0..3 {
                        let mixed =
                            u16::from(color[i]) * strength + u16::from(under[i]) * (255 - strength);
                        under[i] = (mixed / 255) as u8;
                    }
                } else {
                    *under = color; // the canvas shows through it
                }
            }
        }
    }
}
