//! Triangles, kept as small as the picture allows.

use super::{Box3, Vec3};

/// Triangles in a row that are placed, or skipped, together.
pub(crate) const CLUSTER: usize = 256;

/// Triangles that share one material. Corners point into the vertex lists.
#[derive(Default)]
pub(crate) struct Part {
    pub corners: Vec<[u32; 3]>,
    pub points: Vec<Vec3>,
    /// Empty without a texture.
    pub uvs: Vec<[f32; 2]>,
    /// sRGB at each vertex. Empty when `tint` colors the whole part.
    pub colors: Vec<[u16; 3]>,
    /// sRGB from 0 to 1, multiplied with the texture.
    pub tint: Vec3,
    pub texture: Option<usize>,
    /// The box around every `CLUSTER` triangles. `Model::new` fills it in.
    pub boxes: Vec<Box3>,
}

impl Part {
    pub(crate) fn measure(&mut self) {
        let around = |corners: &[[u32; 3]]| {
            let corners = corners.as_flattened().iter();
            Box3::around(corners.map(|&i| self.points[i as usize]))
        };
        self.boxes = self.corners.chunks(CLUSTER).map(around).collect();
    }
}
