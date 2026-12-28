//! Everything shown from one file.

use super::{Box3, Part, Texture, Vec3};

/// All parts, with the sphere around them, which stays the same size at any angle.
pub struct Model {
    pub(crate) parts: Vec<Part>,
    pub(crate) textures: Vec<Texture>,
    /// What could not be shown.
    pub warning: Option<String>,
    pub(crate) center: Vec3,
    pub(crate) radius: f32,
}

impl Model {
    pub(crate) fn new(
        mut parts: Vec<Part>,
        textures: Vec<Texture>,
        warning: Option<String>,
    ) -> Self {
        for part in &mut parts {
            part.measure();
        }
        // Every vertex belongs to a triangle, so unused ones cannot widen this.
        let points = || parts.iter().flat_map(|p| &p.points).copied();
        let center = Box3::around(points()).center;
        let radius = points()
            .map(|p| {
                let d: Vec3 = std::array::from_fn(|i| p[i] - center[i]);
                d[0].hypot(d[1]).hypot(d[2])
            })
            .fold(0.0, f32::max);
        Self {
            parts,
            textures,
            warning,
            center,
            radius,
        }
    }

    pub(crate) fn triangles(&self) -> usize {
        self.parts.iter().map(|part| part.corners.len()).sum()
    }

    pub(crate) fn vertices(&self) -> usize {
        self.parts.iter().map(|part| part.points.len()).sum()
    }

    /// The sides of the box around the model, along x, y and z.
    pub(crate) fn extent(&self) -> Vec3 {
        // From the boxes of the clusters, of which there are few.
        let boxes = self.parts.iter().flat_map(|part| &part.boxes);
        let corners = boxes.flat_map(|b| {
            [-1.0, 1.0].map(|side| std::array::from_fn(|i| b.center[i] + side * b.half[i]))
        });
        Box3::around(corners).half.map(|half| 2.0 * half)
    }
}
