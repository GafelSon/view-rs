//! The data all parts share.

mod blocks;
mod bounds;
pub(crate) mod camera;
#[cfg(test)]
mod cube;
mod light;
mod model;
mod part;
mod texture;

pub mod extension;
pub mod journal;

pub(crate) use bounds::Box3;
pub use camera::Camera;
pub use light::{Light, Shine};
pub use model::Model;
pub(crate) use part::{CLUSTER, Part};
pub(crate) use texture::{Pixels, Texture};

pub type Vec3 = [f32; 3];
