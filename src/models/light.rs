//! The light on the model, which stays where it is as the model turns.

use super::Vec3;

/// Where it comes from at first: x right, y down, z towards the viewer.
const START: Vec3 = [-0.33, -0.67, 0.67];

/// Kept in whole percents and degrees, as they are shown and stepped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    /// What a face turned to the light gets from it.
    pub(crate) strength: i16,
    /// What every face gets.
    pub(crate) ambient: i16,
    /// Degrees from the start, around and upwards.
    pub(crate) turn: i16,
    pub(crate) lift: i16,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            strength: 65,
            ambient: 35,
            turn: 0,
            lift: 0,
        }
    }
}

/// A light as the renderers take it.
#[derive(Clone, Copy)]
pub struct Shine {
    pub(crate) towards: Vec3,
    pub(crate) strength: f32,
    pub(crate) ambient: f32,
}

impl Light {
    pub fn shine(self) -> Shine {
        let towards = if (self.turn, self.lift) == (0, 0) {
            START
        } else {
            let [x, down, z] = START;
            let around = x.atan2(z) + f32::from(self.turn).to_radians();
            let up = (-down).atan2(x.hypot(z)) + f32::from(self.lift).to_radians();
            let up = up.clamp(-89f32.to_radians(), 89f32.to_radians());
            [up.cos() * around.sin(), -up.sin(), up.cos() * around.cos()]
        };
        Shine {
            towards,
            strength: f32::from(self.strength) / 100.0,
            ambient: f32::from(self.ambient) / 100.0,
        }
    }
}
