//! A picture that colors triangles.

use gltf::texture::WrappingMode;

use super::blocks::Blocks;

/// Pictures with no more pixels stay exact: they are cheap to keep, and often
/// palettes, whose neighbors have nothing in common.
const SMALL: usize = 256 * 256;

pub(crate) struct Texture {
    width: usize,
    height: usize,
    pixels: Pixels,
    wrap: [WrappingMode; 2],
}

/// Row by row from the top.
pub(crate) enum Pixels {
    Gray(Vec<u8>),
    Rgb(Vec<u8>),
    Packed(Blocks),
}

impl Texture {
    /// `pixels` holds one byte for a gray pixel, or red, green and blue.
    pub fn new(
        [width, height]: [usize; 2],
        pixels: Vec<u8>,
        gray: bool,
        wrap: [WrappingMode; 2],
    ) -> Self {
        let pixels = if gray {
            Pixels::Gray(pixels)
        } else if width * height <= SMALL {
            Pixels::Rgb(pixels)
        } else {
            Pixels::Packed(Blocks::pack(&pixels, width, height))
        };
        Self {
            width,
            height,
            pixels,
            wrap,
        }
    }

    /// The pixel nearest to `uv`.
    #[inline(always)] // runs for every pixel drawn
    pub fn sample(&self, uv: [f32; 2]) -> [u8; 3] {
        let at = |value: f32, wrap: WrappingMode, size: usize| {
            let unit = match wrap {
                WrappingMode::ClampToEdge => value.clamp(0.0, 1.0),
                WrappingMode::Repeat => value - value.floor(),
                WrappingMode::MirroredRepeat => 1.0 - (value.rem_euclid(2.0) - 1.0).abs(),
            };
            ((unit * size as f32) as usize).min(size - 1)
        };
        let x = at(uv[0], self.wrap[0], self.width);
        let y = at(uv[1], self.wrap[1], self.height);
        self.texel(x, y)
    }

    pub(crate) fn pixels(&self) -> &Pixels {
        &self.pixels
    }

    pub(crate) fn size(&self) -> [usize; 2] {
        [self.width, self.height]
    }

    /// The memory the pixels take.
    pub(crate) fn bytes(&self) -> u64 {
        (match &self.pixels {
            Pixels::Gray(pixels) | Pixels::Rgb(pixels) => pixels.len(),
            Pixels::Packed(blocks) => blocks.raw().1.len(),
        }) as u64
    }

    /// The pixel in column `x` of row `y`.
    pub(crate) fn texel(&self, x: usize, y: usize) -> [u8; 3] {
        let at = y * self.width + x;
        match &self.pixels {
            Pixels::Packed(blocks) => blocks.color(x, y),
            Pixels::Gray(pixels) => [pixels[at]; 3],
            Pixels::Rgb(pixels) => {
                let p = &pixels[at * 3..at * 3 + 3];
                [p[0], p[1], p[2]]
            }
        }
    }

    pub(crate) fn wrap(&self) -> [WrappingMode; 2] {
        self.wrap
    }
}
