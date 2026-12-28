//! Places the model in the view.

use std::ops::Range;

use crate::models::{Box3, Camera, Model, Vec3};

/// How much of the view's shorter side the model fills at the start.
pub(crate) const FILL: f32 = 0.9;

/// Places model points in the view: x right, y down, z towards the viewer.
pub struct Projection<T> {
    turn: T,
    center: Vec3,
    scale: f32,
    middle: [f32; 2],
}

impl Projection<()> {
    pub fn new(
        model: &Model,
        camera: Camera,
        [width, height]: [usize; 2],
    ) -> Projection<impl Fn(Vec3) -> Vec3> {
        let fit = width.min(height) as f32 * FILL / (2.0 * model.radius).max(f32::MIN_POSITIVE);
        Projection {
            turn: camera.turn(),
            center: model.center,
            scale: fit * camera.zoom,
            middle: [width as f32 / 2.0, height as f32 / 2.0],
        }
    }
}

impl<T: Fn(Vec3) -> Vec3> Projection<T> {
    pub fn point(&self, p: Vec3) -> Vec3 {
        let p = (self.turn)(std::array::from_fn(|i| p[i] - self.center[i]));
        [
            p[0] * self.scale + self.middle[0],
            self.middle[1] - p[1] * self.scale,
            p[2] * self.scale,
        ]
    }

    /// Columns and rows that a box can touch, with a pixel to spare for rounding.
    pub fn cover(&self, area: &Box3, size: [usize; 2]) -> [Range<usize>; 2] {
        let center = self.point(area.center);
        let mut reach = [0.0; 2];
        for (axis, half) in area.half.into_iter().enumerate() {
            let mut edge = [0.0; 3];
            edge[axis] = half;
            let edge = (self.turn)(edge);
            reach[0] += edge[0].abs() * self.scale;
            reach[1] += edge[1].abs() * self.scale;
        }
        std::array::from_fn(|i| {
            let low = (center[i] - reach[i] - 1.0).max(0.0) as usize;
            let high = (center[i] + reach[i] + 1.0).ceil().max(0.0) as usize;
            low.min(size[i])..high.min(size[i])
        })
    }
}
