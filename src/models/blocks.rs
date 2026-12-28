//! Colors packed to a quarter of their size.
//!
//! Every 4 x 4 pixels keep two colors, and for each pixel one of eight steps
//! between them. Neighbors are mostly alike, so little is lost.

use super::Vec3;

const SIDE: usize = 4;
const STEPS: u32 = 7;

pub(crate) struct Blocks {
    /// Blocks in a row.
    across: usize,
    list: Vec<Block>,
}

impl Blocks {
    /// `pixels` holds red, green and blue, row by row. Neither side may be zero.
    pub fn pack(pixels: &[u8], width: usize, height: usize) -> Self {
        let pixels = pixels.as_chunks::<3>().0;
        let across = width.div_ceil(SIDE);
        let down = height.div_ceil(SIDE);
        let mut list = Vec::with_capacity(across * down);
        for top in (0..height).step_by(SIDE) {
            for left in (0..width).step_by(SIDE) {
                list.push(Block::pack(std::array::from_fn(|i| {
                    // Past the edge, the last pixel repeats.
                    let x = (left + i % SIDE).min(width - 1);
                    let y = (top + i / SIDE).min(height - 1);
                    pixels[y * width + x]
                })));
            }
        }
        Self { across, list }
    }

    /// The number of blocks in a row and in a column, and their bytes.
    pub fn raw(&self) -> ([usize; 2], &[u8]) {
        let size = [self.across, self.list.len() / self.across];
        // SAFETY: a `Block` is only bytes, with no padding between them.
        let bytes = unsafe {
            std::slice::from_raw_parts(self.list.as_ptr().cast(), size_of_val(&self.list[..]))
        };
        (size, bytes)
    }

    #[inline(always)] // runs for every pixel drawn
    pub fn color(&self, x: usize, y: usize) -> [u8; 3] {
        let block = &self.list[y / SIDE * self.across + x / SIDE];
        let [a, b, c, d, e, f] = block.steps;
        let steps = u64::from_le_bytes([a, b, c, d, e, f, 0, 0]);
        let step = (steps >> ((y % SIDE * SIDE + x % SIDE) * 3)) as u32 & STEPS;
        let [from, to] = block.ends;
        std::array::from_fn(|k| {
            let sum = u32::from(from[k]) * (STEPS - step) + u32::from(to[k]) * step;
            ((sum + STEPS / 2) / STEPS) as u8
        })
    }
}

/// Twelve bytes, which the shader of the graphics processor reads too.
#[repr(C)]
struct Block {
    ends: [[u8; 3]; 2],
    /// Three bits per pixel, row by row, lowest first.
    steps: [u8; 6],
}

impl Block {
    fn pack(pixels: [[u8; 3]; SIDE * SIDE]) -> Self {
        if pixels.iter().all(|p| *p == pixels[0]) {
            return Self {
                ends: [pixels[0]; 2],
                steps: [0; 6],
            };
        }
        let colors = pixels.map(|p| p.map(f32::from));
        let mean: Vec3 =
            std::array::from_fn(|k| colors.iter().map(|c| c[k]).sum::<f32>() / colors.len() as f32);
        let offsets = colors.map(|c| std::array::from_fn(|k| c[k] - mean[k]));
        let line = main_direction(&offsets);
        let along = offsets.map(|o| dot(o, line));
        let low = along.iter().copied().fold(f32::INFINITY, f32::min);
        let high = along.iter().copied().fold(f32::NEG_INFINITY, f32::max);

        let end = |at: f32| std::array::from_fn(|k| (mean[k] + line[k] * at).round() as u8);
        let scale = STEPS as f32 / (high - low).max(f32::MIN_POSITIVE);
        let mut steps = 0;
        for (i, at) in along.iter().enumerate() {
            steps |= (((at - low) * scale).round() as u64).min(STEPS.into()) << (i * 3);
        }
        let [a, b, c, d, e, f, ..] = steps.to_le_bytes();
        Self {
            ends: [end(low), end(high)],
            steps: [a, b, c, d, e, f],
        }
    }
}

/// The direction, of length one, in which the colors differ most.
fn main_direction(offsets: &[Vec3; SIDE * SIDE]) -> Vec3 {
    // How the channels vary together. Turning a direction by it brings it closer.
    let mut spread = [[0.0; 3]; 3];
    for offset in offsets {
        for (row, value) in spread.iter_mut().zip(offset) {
            for (sum, other) in row.iter_mut().zip(offset) {
                *sum += value * other;
            }
        }
    }
    // The longest row cannot be at a right angle to the direction sought.
    let mut line = spread.into_iter().fold(
        [0.0; 3],
        |a: Vec3, b| {
            if dot(b, b) > dot(a, a) { b } else { a }
        },
    );
    for _ in 0..3 {
        let next = spread.map(|row| dot(row, line));
        let length = dot(next, next).sqrt();
        line = next.map(|v| v / length);
    }
    line
}

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
