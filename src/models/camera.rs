//! Where the model is seen from.

use super::Vec3;

const DRAG_SPEED: f32 = 0.5; // degrees per pixel dragged
const MAX_PITCH: f32 = 89.0; // degrees; further would turn the model over
const ZOOM_SPEED: f32 = 0.005; // per pixel scrolled
pub(crate) const ZOOM_LIMITS: (f32, f32) = (0.1, 20.0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub(crate) yaw: f32,
    pub(crate) pitch: f32,
    pub(crate) zoom: f32,
}

impl Default for Camera {
    /// Shows the front, right and top.
    fn default() -> Self {
        Self {
            yaw: -35.0,
            pitch: 25.0,
            zoom: 1.0,
        }
    }
}

impl Camera {
    /// Turns the model with a drag of `dx`, `dy` pixels (y down).
    pub fn rotate(&mut self, dx: f32, dy: f32) {
        self.yaw = (self.yaw + dx * DRAG_SPEED) % 360.0;
        self.pitch = (self.pitch + dy * DRAG_SPEED).clamp(-MAX_PITCH, MAX_PITCH);
    }

    /// Scrolling up enlarges the model.
    pub fn zoom(&mut self, scroll: f32) {
        let (min, max) = ZOOM_LIMITS;
        self.zoom = (self.zoom * (scroll * ZOOM_SPEED).exp()).clamp(min, max);
    }

    pub(crate) fn turn(&self) -> impl Fn(Vec3) -> Vec3 + use<> {
        let (sin_yaw, cos_yaw) = self.yaw.to_radians().sin_cos();
        let (sin_pitch, cos_pitch) = self.pitch.to_radians().sin_cos();
        move |p| {
            let x = cos_yaw * p[0] + sin_yaw * p[2];
            let z = -sin_yaw * p[0] + cos_yaw * p[2];
            let y = cos_pitch * p[1] - sin_pitch * z;
            [x, y, sin_pitch * p[1] + cos_pitch * z]
        }
    }
}
