//! What the tests share.

use gpui::{Bounds, Pixels};
use gpui::{
    Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext, VisualTestContext, font,
    point, px,
};
use ui::ActiveTheme as _;

use crate::{
    app::{Viewer, init},
    services::extensions::Folders,
};

/// Starts with everything installed, into a folder of this test's own.
pub(crate) fn start(cx: &mut TestAppContext) {
    static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let count = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let installed = std::env::temp_dir().join(format!("gafview-{}-{count}", std::process::id()));
    _ = std::fs::remove_dir_all(&installed);
    let folders = Folders {
        installed,
        ..Folders::of_the_app()
    };
    cx.update(|cx| init(folders, cx).unwrap());
}

pub(crate) fn open(cx: &mut TestAppContext) -> &mut VisualTestContext {
    start(cx);
    let (_, cx) = cx.add_window_view(|window, cx| Viewer::new(font("Helvetica"), window, cx));
    cx.run_until_parked();
    cx
}

pub(crate) fn shows(cx: &mut VisualTestContext, icon: &'static str) -> bool {
    cx.debug_bounds(icon).is_some()
}

pub(crate) fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.run_until_parked();
    cx.debug_bounds(name).unwrap()
}

/// Drags the canvas edge sideways by `by`.
pub(crate) fn drag_edge(cx: &mut VisualTestContext, by: f32) {
    let from = bounds(cx, "resize-handle").center();
    let to = point(from.x + px(by), from.y);
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    for position in [point(from.x + px(by / 2.), from.y), to] {
        cx.simulate_mouse_move(position, MouseButton::Left, Modifiers::none());
    }
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
}

pub(crate) fn double_click_edge(cx: &mut VisualTestContext) {
    let position = bounds(cx, "resize-handle").center();
    cx.simulate_event(MouseDownEvent {
        position,
        button: MouseButton::Left,
        click_count: 2,
        ..Default::default()
    });
    cx.simulate_event(MouseUpEvent {
        position,
        button: MouseButton::Left,
        click_count: 2,
        ..Default::default()
    });
}

pub(crate) fn theme_name(cx: &mut VisualTestContext) -> String {
    cx.run_until_parked();
    cx.update(|_, cx| cx.theme().name.to_string())
}

/// Model files in a folder of this test's own.
pub(crate) fn models(names: &[&str]) -> Vec<std::path::PathBuf> {
    static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let count = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let folder =
        std::env::temp_dir().join(format!("gafview-models-{}-{count}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    names
        .iter()
        .map(|name| {
            let path = folder.join(name);
            std::fs::write(&path, "model").unwrap();
            path
        })
        .collect()
}

pub(crate) fn click(cx: &mut VisualTestContext, name: &'static str) {
    let at = bounds(cx, name).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}
