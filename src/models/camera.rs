//! Where the model is seen from.

use super::{Light, Vec3};

const DRAG_SPEED: f32 = 0.5; // degrees per pixel dragged
const MAX_PITCH: f32 = 89.0; // degrees; further would turn the model over
const ZOOM_SPEED: f32 = 0.005; // per pixel scrolled
pub(crate) const ZOOM_LIMITS: (f32, f32) = (0.1, 20.0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub(crate) yaw: f32,
    pub(crate) pitch: f32,
    pub(crate) zoom: f32,
    /// How far the model is moved right and down, in shorter sides of the view.
    pub(crate) pan: [f32; 2],
    /// Set once chosen. Until then the floor comes with perspective.
    pub(crate) perspective: Option<bool>,
    /// Draws the model without its textures.
    pub(crate) plain: bool,
    pub(crate) light: Light,
}

impl Default for Camera {
    /// Shows the front, right and top.
    fn default() -> Self {
        Self {
            yaw: -35.0,
            pitch: 25.0,
            zoom: 1.0,
            pan: [0.0; 2],
            perspective: None,
            plain: false,
            light: Light::default(),
        }
    }
}

impl Camera {
    /// Back to the starting view. The light is not part of it.
    pub fn reset(&mut self) {
        *self = Self {
            light: self.light,
            ..Self::default()
        };
    }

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

    /// Looks from these angles, which may be straight from above or below.
    pub fn look(&mut self, yaw: f32, pitch: f32) {
        (self.yaw, self.pitch) = (yaw, pitch);
    }

    /// Moves the model by `dx`, `dy` in a view whose shorter side is `side`.
    pub fn move_by(&mut self, dx: f32, dy: f32, side: f32) {
        let side = side.max(1.0);
        self.pan = [self.pan[0] + dx / side, self.pan[1] + dy / side];
    }

    /// `usual` is what holds while nothing is chosen.
    pub fn toggle_perspective(&mut self, usual: bool) {
        self.perspective = Some(!self.perspective.unwrap_or(usual));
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
