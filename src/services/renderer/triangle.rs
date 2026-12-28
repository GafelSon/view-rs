//! One triangle in the view.

use std::ops::Range;

use crate::models::{Shine, Vec3};

pub struct Triangle {
    pub a: Vec3,
    /// From `a` to the second and the third corner.
    pub u: Vec3,
    pub v: Vec3,
    /// Twice the area in the view. Negative when seen from behind.
    pub area: f32,
    /// How brightly it is lit, from 0 to 1.
    pub shade: f32,
}

impl Triangle {
    /// `shape` holds the corners without perspective, which gives the light.
    /// `None` if it is seen edge-on.
    pub fn new([a, b, c]: [Vec3; 3], shape: [Vec3; 3], light: &Shine) -> Option<Self> {
        let u: Vec3 = std::array::from_fn(|i| b[i] - a[i]);
        let v: Vec3 = std::array::from_fn(|i| c[i] - a[i]);
        let area = u[0] * v[1] - u[1] * v[0];
        let [p, q, r] = shape;
        let s: Vec3 = std::array::from_fn(|i| q[i] - p[i]);
        let t: Vec3 = std::array::from_fn(|i| r[i] - p[i]);
        let normal = [
            s[1] * t[2] - s[2] * t[1],
            s[2] * t[0] - s[0] * t[2],
            s[0] * t[1] - s[1] * t[0],
        ];
        let length = normal.iter().map(|n| n * n).sum::<f32>().sqrt();
        if area == 0.0 || !length.is_finite() {
            return None;
        }

        // Both sides are lit, so inconsistent winding still shows.
        let facing = area.signum();
        let diffuse = (0..3)
            .map(|i| facing * normal[i] / length * light.towards[i])
            .sum::<f32>();
        let shade = light.ambient + light.strength * diffuse.max(0.0);
        Some(Self {
            a,
            u,
            v,
            area,
            shade,
        })
    }

    /// How much each corner counts at a point. `None` outside the triangle.
    #[inline(always)] // runs for every pixel tested
    pub fn weights(&self, x: f32, y: f32) -> Option<Vec3> {
        let Self { a, u, v, area, .. } = self;
        let b = ((x - a[0]) * v[1] - (y - a[1]) * v[0]) / area;
        let c = ((y - a[1]) * u[0] - (x - a[0]) * u[1]) / area;
        if b < 0.0 || c < 0.0 || b + c > 1.0 {
            return None;
        }
        Some([1.0 - b - c, b, c])
    }

    #[inline(always)]
    pub fn depth(&self, [_, b, c]: Vec3) -> f32 {
        self.a[2] + b * self.u[2] + c * self.v[2]
    }
}

/// The pixels along one axis that the corners span, inside `within`.
pub fn cover(points: &[Vec3; 3], axis: usize, within: &Range<usize>) -> Range<usize> {
    let [a, b, c] = points.map(|p| p[axis]);
    let low = a.min(b).min(c).max(0.0) as usize;
    let high = a.max(b).max(c).ceil() as usize;
    low.max(within.start)..high.min(within.end)
}
