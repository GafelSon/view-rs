//! The colors of the window.

use gpui::{Rgba, rgb};

use crate::services::renderer::BACKGROUND;

pub const TEXT: u32 = 0xe0e0e0;
pub const ERROR: u32 = 0xff8080;
pub const BUTTON: u32 = 0x3a3f47;
pub const BUTTON_HOVER: u32 = 0x4a515c;

/// The same as behind the model, so that the picture has no visible border.
pub fn background() -> Rgba {
    let [b, g, r, _] = BACKGROUND;
    rgb(u32::from_be_bytes([0, r, g, b]))
}
