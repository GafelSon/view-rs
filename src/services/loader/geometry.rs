//! The vertices of a primitive as the file lists them.

use gltf::{buffer::Data, mesh::Mode};

use crate::{
    models::Vec3,
    utils::matrix::{Matrix, transform},
};

pub struct Geometry {
    mode: Mode,
    indices: Option<Vec<u32>>,
    /// In world space.
    pub points: Vec<Vec3>,
    pub uvs: Option<Vec<[f32; 2]>>,
    /// Linear light.
    pub colors: Option<Vec<[f32; 4]>>,
}

impl Geometry {
    /// `None` without readable positions. `coordinates` is the set to read for a texture.
    pub fn read(
        primitive: &gltf::Primitive,
        world: Matrix,
        coordinates: Option<u32>,
        buffers: &[Data],
    ) -> Option<Self> {
        let reader = primitive.reader(|b| buffers.get(b.index()).map(|d| d.0.as_slice()));
        let positions = reader.read_positions()?;
        Some(Self {
            mode: primitive.mode(),
            indices: reader.read_indices().map(|i| i.into_u32().collect()),
            points: positions.map(|p| transform(world, p)).collect(),
            uvs: coordinates
                .and_then(|set| reader.read_tex_coords(set))
                .map(|uvs| uvs.into_f32().collect()),
            colors: reader
                .read_colors(0)
                .map(|colors| colors.into_rgba_f32().collect()),
        })
    }

    pub fn triangle_count(&self) -> usize {
        let corners = self.indices.as_ref().map_or(self.points.len(), Vec::len);
        match self.mode {
            Mode::Triangles => corners / 3,
            Mode::TriangleStrip | Mode::TriangleFan => corners.saturating_sub(2),
            _ => 0, // points and lines are not drawn
        }
    }

    /// The vertex numbers of triangle `n`, or an error if one does not exist.
    pub fn triangle(&self, n: usize) -> Result<[usize; 3], String> {
        let corners = match self.mode {
            Mode::TriangleStrip => [n, n + 1, n + 2],
            Mode::TriangleFan => [0, n + 1, n + 2],
            _ => [n * 3, n * 3 + 1, n * 3 + 2],
        };
        let vertices = match &self.indices {
            Some(indices) => corners.map(|i| indices[i] as usize),
            None => corners,
        };
        if vertices.iter().any(|&i| i >= self.points.len()) {
            return Err("the file has an index outside its vertex list".into());
        }
        Ok(vertices)
    }

    pub fn is_finite(&self, triangle: [usize; 3]) -> bool {
        triangle
            .iter()
            .all(|&i| self.points[i].iter().all(|v| v.is_finite()))
    }
}
