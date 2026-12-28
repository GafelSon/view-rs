//! Boxes around points.

use super::Vec3;

/// An axis-aligned box.
#[derive(Clone, Copy)]
pub(crate) struct Box3 {
    pub center: Vec3,
    pub half: Vec3,
}

impl Box3 {
    pub fn around(points: impl Iterator<Item = Vec3>) -> Self {
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for p in points {
            for i in 0..3 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
        let center: Vec3 = std::array::from_fn(|i| (min[i] + max[i]) / 2.0);
        // Measured from the rounded center, so the box never comes out too small.
        let half = std::array::from_fn(|i| (max[i] - center[i]).max(center[i] - min[i]));
        Self { center, half }
    }
}
