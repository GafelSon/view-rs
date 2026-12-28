//! The color of a triangle at each of its points.

use crate::models::{Part, Texture, Vec3};

pub struct Surface<'a> {
    shade: f32,
    /// The part's color as it is lit.
    lit: Vec3,
    /// The color of the whole triangle, if neither of the two below changes it.
    flat: [u8; 4],
    texture: Option<(&'a Texture, [[f32; 2]; 3])>,
    /// Color at each corner.
    tints: Option<[Vec3; 3]>,
}

impl<'a> Surface<'a> {
    pub fn new(part: &Part, texture: Option<&'a Texture>, corners: [u32; 3], shade: f32) -> Self {
        let corners = corners.map(|i| i as usize);
        let tint = |i: usize| part.colors[i].map(|c| f32::from(c) / f32::from(u16::MAX));
        let lit = part.tint.map(|t| t * shade);
        Self {
            shade,
            lit,
            flat: bgra([255; 3], lit),
            texture: texture.map(|t| (t, corners.map(|i| part.uvs[i]))),
            tints: (!part.colors.is_empty()).then(|| corners.map(tint)),
        }
    }

    #[inline(always)] // runs for every pixel drawn
    pub fn color(&self, weights: Vec3) -> [u8; 4] {
        if self.texture.is_none() && self.tints.is_none() {
            return self.flat;
        }
        let texel = match &self.texture {
            Some((texture, uvs)) => texture.sample(blend(weights, uvs)),
            None => [255; 3],
        };
        let lit = match &self.tints {
            Some(tints) => blend(weights, tints).map(|t| t * self.shade),
            None => self.lit,
        };
        bgra(texel, lit)
    }
}

/// The value between those at the three corners.
#[inline(always)]
fn blend<const N: usize>(weights: Vec3, [a, b, c]: &[[f32; N]; 3]) -> [f32; N] {
    std::array::from_fn(|i| weights[0] * a[i] + weights[1] * b[i] + weights[2] * c[i])
}

#[inline(always)]
fn bgra(texel: [u8; 3], lit: Vec3) -> [u8; 4] {
    // Adding a half and cutting off rounds, as no value is below zero.
    let [r, g, b]: [u8; 3] = std::array::from_fn(|i| (f32::from(texel[i]) * lit[i] + 0.5) as u8);
    [b, g, r, 0xff]
}
