//! GafView, a small, light viewer for glTF models, drawn on the CPU.
//!
//! - `ui`: what the window looks like
//! - `app`: the state behind it, and what the user can do
//! - `services`: files, themes, extensions, reading and drawing models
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
