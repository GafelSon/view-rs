//! Places the model in the view.

use std::ops::Range;

use crate::models::{Box3, Camera, Model, Vec3};

/// How much of the view's shorter side the model fills at the start.
pub(crate) const FILL: f32 = 0.9;

/// How far the eye is in perspective, in model radii.
const EYE: f32 = 5.0;

/// Undoes the perspective of a point in the view.
#[derive(Clone, Copy)]
pub struct Lens {
    middle: [f32; 2],
    /// From the eye to the middle of the model.
    pub(super) distance: f32,
}

impl Lens {
    /// Larger for a nearer point, and changes evenly across a flat face.
    pub fn nearness(&self, p: Vec3) -> f32 {
        1.0 + p[2] / self.distance
    }

    /// Where the point is before the perspective, from the view's middle.
    pub fn flat(&self, p: Vec3) -> Vec3 {
        let near = self.nearness(p);
        [
            (p[0] - self.middle[0]) / near,
            (p[1] - self.middle[1]) / near,
            p[2] / near,
        ]
    }
}

/// Places model points in the view: x right, y down, z towards the viewer.
pub struct Projection<T> {
    turn: T,
    center: Vec3,
    pub(super) scale: f32,
    pub(super) middle: [f32; 2],
    /// `None` draws without perspective.
    pub lens: Option<Lens>,
}

impl Projection<()> {
    pub fn new(
        model: &Model,
        camera: Camera,
        [width, height]: [usize; 2],
        perspective: bool,
    ) -> Projection<impl Fn(Vec3) -> Vec3> {
        let fit = width.min(height) as f32 * FILL / (2.0 * model.radius).max(f32::MIN_POSITIVE);
        let scale = fit * camera.zoom;
        let side = width.min(height) as f32;
        let middle = [
            width as f32 / 2.0 + camera.pan[0] * side,
            height as f32 / 2.0 + camera.pan[1] * side,
        ];
        let lens = camera.perspective.unwrap_or(perspective).then(|| Lens {
            middle,
            // Zooming out moves the eye back, so the wider floor stays in front of it.
            distance: (EYE * model.radius * fit * camera.zoom.max(1.0)).max(f32::MIN_POSITIVE),
        });
        Projection {
            turn: camera.turn(),
            center: model.center,
            scale,
            middle,
            lens,
        }
    }
}

impl<T: Fn(Vec3) -> Vec3> Projection<T> {
    pub fn point(&self, p: Vec3) -> Vec3 {
        let p = (self.turn)(std::array::from_fn(|i| p[i] - self.center[i]));
        let [x, y, z] = p.map(|v| v * self.scale);
        // What is nearer the eye looks larger. The depth is divided too, so that
        // it changes evenly across a flat face.
        let near = self
            .lens
            .map_or(1.0, |lens| 1.0 / (1.0 - z / lens.distance));
        [
            x * near + self.middle[0],
            self.middle[1] - y * near,
            z * near,
        ]
    }

    /// Columns and rows that a box can touch, with a pixel to spare for rounding.
    pub fn cover(&self, area: &Box3, size: [usize; 2]) -> [Range<usize>; 2] {
        let (mut min, mut max) = ([f32::MAX; 2], [f32::MIN; 2]);
        for corner in 0..8 {
            let p = self.point(std::array::from_fn(|i| {
                let side = if corner >> i & 1 == 0 { -1.0 } else { 1.0 };
                area.center[i] + side * area.half[i]
            }));
            for i in 0..2 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
        std::array::from_fn(|i| {
            let low = (min[i] - 1.0).max(0.0) as usize;
            let high = (max[i] + 1.0).ceil().max(0.0) as usize;
            low.min(size[i])..high.min(size[i])
        })
    }
}
