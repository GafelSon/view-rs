//! Small helpers that know nothing of the app.

#[cfg(target_os = "macos")]
pub mod allocator;
pub mod file;
#[cfg(target_os = "macos")]
mod pages;
