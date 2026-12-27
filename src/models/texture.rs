//! A picture that colors triangles.

use gltf::texture::WrappingMode;

pub(crate) struct Texture {
    pub width: usize,
    pub height: usize,
    /// Row by row from the top: one byte for a gray pixel, or red, green and blue.
    pub pixels: Vec<u8>,
    pub gray: bool,
    pub wrap: [WrappingMode; 2],
}

impl Texture {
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
        let at = y * self.width + x;
        if self.gray {
            [self.pixels[at]; 3]
        } else {
            let p = &self.pixels[at * 3..at * 3 + 3];
            [p[0], p[1], p[2]]
        }
    }
}
