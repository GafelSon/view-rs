//! The model in memory, and where it is seen from.

mod blocks;
mod bounds;
pub(crate) mod camera;
mod cube;
mod model;
mod part;
mod texture;

pub(crate) use bounds::Box3;
pub use camera::Camera;
pub use model::Model;
pub(crate) use part::{CLUSTER, Part};
pub(crate) use texture::Texture;

pub type Vec3 = [f32; 3];
