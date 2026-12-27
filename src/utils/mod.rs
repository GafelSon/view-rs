//! Small helpers that know nothing of the app.

#[cfg(target_os = "macos")]
pub mod allocator;
pub(crate) mod color;
mod footprint;
pub(crate) mod matrix;
#[cfg(target_os = "macos")]
mod pages;
pub mod usage;
