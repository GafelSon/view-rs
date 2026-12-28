//! Packs a primitive into a part.
//!
//! Copies only the vertices that triangles use: files may share one long
//! vertex list between many primitives.

use gltf::buffer::Data;

use super::{geometry::Geometry, textures::TextureUse};
use crate::{
    models::Part,
    utils::{color::to_srgb, matrix::Matrix},
};

/// Marks a vertex of the file that no triangle has used yet.
const UNUSED: u32 = u32::MAX;

pub fn build(
    primitive: &gltf::Primitive,
    world: Matrix,
    texture: Option<TextureUse>,
    buffers: &[Data],
) -> Result<Part, String> {
    let coordinates = texture.map(|t| t.coordinates);
    let Some(geometry) = Geometry::read(primitive, world, coordinates, buffers) else {
        return Ok(Part::default());
    };
    let material = primitive.material().pbr_metallic_roughness();
    let mut packer = Packer::new(&geometry, material.base_color_factor());
    packer.part.texture = texture.filter(|_| geometry.uvs.is_some()).map(|t| t.place);
    for n in 0..geometry.triangle_count() {
        let triangle = geometry.triangle(n)?;
        if geometry.is_finite(triangle) {
            let corners = triangle.map(|i| packer.vertex(i));
            packer.part.corners.push(corners);
        }
    }
    Ok(packer.finish())
}

struct Packer<'a> {
    geometry: &'a Geometry,
    /// The material's color, as linear light.
    factor: [f32; 4],
    /// Where each vertex of the file went in `part`.
    places: Vec<u32>,
    part: Part,
}

impl<'a> Packer<'a> {
    fn new(geometry: &'a Geometry, factor: [f32; 4]) -> Self {
        Self {
            geometry,
            factor,
            places: vec![UNUSED; geometry.points.len()],
            part: Part {
                corners: Vec::with_capacity(geometry.triangle_count()),
                tint: std::array::from_fn(|k| to_srgb(factor[k])),
                ..Part::default()
            },
        }
    }

    /// The place of vertex `i` in the part, copying it there on first use.
    fn vertex(&mut self, i: usize) -> u32 {
        if self.places[i] == UNUSED {
            self.places[i] = self.part.points.len() as u32;
            self.part.points.push(self.geometry.points[i]);
            if let Some(uvs) = &self.geometry.uvs {
                self.part.uvs.push(uvs.get(i).copied().unwrap_or_default());
            }
            if let Some(colors) = &self.geometry.colors {
                let color = colors.get(i).copied().unwrap_or([1.0; 4]);
                self.part.colors.push(std::array::from_fn(|k| {
                    (to_srgb(self.factor[k] * color[k]) * f32::from(u16::MAX)).round() as u16
                }));
            }
        }
        self.places[i]
    }

    fn finish(mut self) -> Part {
        self.part.corners.shrink_to_fit();
        self.part.points.shrink_to_fit();
        self.part.uvs.shrink_to_fit();
        self.part.colors.shrink_to_fit();
        self.part
    }
}
