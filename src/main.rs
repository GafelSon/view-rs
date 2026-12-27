//! view-rs - A small, light viewer for glTF models

use std::path::PathBuf;

use gpui::{App, Bounds, WindowBounds, WindowOptions, prelude::*, px, size};
use gpui_platform::application;
use view_rs::app::Viewer;

#[cfg(target_os = "macos")]
#[global_allocator]
static ALLOCATOR: view_rs::utils::allocator::Allocator = view_rs::utils::allocator::Allocator;

fn main() {
    let path = std::env::args_os().nth(1).map(PathBuf::from);

    application().run(move |cx: &mut App| {
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(900.0), px(700.0)),
                cx,
            ))),
            ..Default::default()
        };
        cx.open_window(options, |window, cx| {
            cx.new(|cx| Viewer::new(path, window, cx))
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
