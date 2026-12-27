//! The window of GafView, without the viewer yet. Laid out as view-rs is.
//!
//! - `ui`: what the window looks like
//! - `app`: the state behind it, and what the user can do
//! - `services`: files, themes and extensions on disk
//! - `models`: the data all of them share
//! - `utils`: small helpers that know nothing of the app
//!
//! Each may use only those below it.

pub mod app;
pub mod models;
pub mod services;
pub mod ui;
pub mod utils;

#[cfg(test)]
mod tests;
