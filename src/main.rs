//! GafView's window, on its own.

use app_shell::{
    app::{self, Viewer, keys},
    services::{colors, extensions, layout, recent},
};
use assets::Assets;
use gpui::{TaskExt as _, TitlebarOptions, WindowBounds, WindowOptions, point, size};
use ui::prelude::*;

#[cfg(target_os = "macos")]
#[global_allocator]
static ALLOCATOR: app_shell::utils::allocator::Allocator = app_shell::utils::allocator::Allocator;

pub(crate) fn main() {
    gpui_platform::application()
        .with_assets(Assets)
        .run(|cx: &mut App| {
            if let Err(error) = start(cx) {
                eprintln!("could not start: {error:#}");
                cx.quit();
            }
        });
}

pub(crate) fn start(cx: &mut App) -> anyhow::Result<()> {
    Assets.load_fonts(cx)?;
    app::init(extensions::Folders::of_the_app(), cx)?;
    let chosen = concat!(env!("CARGO_MANIFEST_DIR"), "/theme.toml");
    colors::remember_in(chosen.into(), cx)?;
    let recent = concat!(env!("CARGO_MANIFEST_DIR"), "/recent.toml");
    cx.set_global(recent::Recent::read(recent.into()).map_err(anyhow::Error::msg)?);
    let keymap = concat!(env!("CARGO_MANIFEST_DIR"), "/keymap.toml");
    keys::remember_in(keymap.into(), cx);
    let arranged = concat!(env!("CARGO_MANIFEST_DIR"), "/layout.toml");
    cx.set_global(layout::Layout::read(arranged.into()).map_err(anyhow::Error::msg)?);
    cx.on_window_closed(|cx, _| cx.quit()).detach();

    let options = WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, size(px(1178.), px(858.)), cx)),
        window_min_size: Some(size(px(960.), px(600.))),
        titlebar: Some(TitlebarOptions {
            title: Some("GafView".into()),
            appears_transparent: true,
            // Centered in the title bar, as the rest of it is.
            traffic_light_position: Some(point(px(11.), px(13.))),
        }),
        ..Default::default()
    };
    cx.open_window(options, |window, cx| {
        colors::follow_system(window);
        let font = theme_settings::setup_ui_font(window, cx);
        cx.new(|cx| Viewer::new(font, window, cx))
    })
    .detach_and_log_err(cx);
    cx.activate(true);
    Ok(())
}
