//! Small helpers that know nothing of the app.

#[cfg(target_os = "macos")]
pub mod allocator;
pub(crate) mod color;
pub mod file;
pub(crate) mod matrix;
#[cfg(target_os = "macos")]
mod pages;
pub(crate) mod usage;
