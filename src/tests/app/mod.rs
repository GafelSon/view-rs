mod input;
mod open;

use gpui::{TestAppContext, VisualTestContext};

use crate::app::Viewer;

pub fn show_cube(cx: &mut TestAppContext) -> (gpui::Entity<Viewer>, &mut VisualTestContext) {
    cx.add_window_view(|window, cx| Viewer::new(None, window, cx))
}
