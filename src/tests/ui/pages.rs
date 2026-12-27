use gpui::{Modifiers, TestAppContext, VisualTestContext, font, px};

use crate::{app::Viewer, tests::support::*};

#[gpui::test]
fn the_ribbon_button_is_square(cx: &mut TestAppContext) {
    let cx = open(cx);
    let button = cx.debug_bounds("ribbon-models").unwrap().size;
    assert_eq!(button.width, button.height);
}

#[gpui::test]
fn the_ribbon_opens_extensions_and_goes_back(cx: &mut TestAppContext) {
    let cx = open(cx);
    drag_edge(cx, 100.);
    let canvas = bounds(cx, "canvas-box");

    let button = bounds(cx, "ribbon-extensions").center();
    cx.simulate_click(button, Modifiers::none());
    cx.run_until_parked();
    assert!(shows(cx, "extensions-page"));
    let open = bounds(cx, "canvas-box");
    assert_eq!(open.right(), canvas.right(), "the page is inside it");
    cx.simulate_keystrokes("shift-escape");
    cx.run_until_parked();
    assert!(!shows(cx, "ribbon-models"), "every page has a full screen");
    cx.simulate_keystrokes("shift-escape");
    cx.run_until_parked();

    let button = bounds(cx, "ribbon-models").center();
    cx.simulate_click(button, Modifiers::none());
    assert_eq!(bounds(cx, "canvas-box"), open);
    assert!(!shows(cx, "extensions-page"));
}

#[gpui::test]
fn typing_searches_the_extensions(cx: &mut TestAppContext) {
    let cx = open(cx);
    let button = bounds(cx, "ribbon-extensions").center();
    cx.simulate_click(button, Modifiers::none());
    cx.run_until_parked();
    assert!(shows(cx, "card-Hello"));
    for (typed, shown) in [("hel", true), ("zz", false)] {
        cx.simulate_input(typed);
        cx.run_until_parked();
        assert_eq!(shows(cx, "card-Hello"), shown, "after {typed}");
    }
    cx.simulate_keystrokes("backspace backspace");
    cx.run_until_parked();
    assert!(shows(cx, "card-Hello"));
}

#[gpui::test]
fn themes_shows_only_theme_extensions(cx: &mut TestAppContext) {
    let cx = open(cx);
    let click = |cx: &mut VisualTestContext, name| {
        let at = bounds(cx, name).center();
        cx.simulate_click(at, Modifiers::none());
        cx.run_until_parked();
    };
    click(cx, "ribbon-extensions");
    assert!(shows(cx, "card-Hello"));
    click(cx, "kind-themes");
    assert!(!shows(cx, "card-Hello") && shows(cx, "card-Ayu"));
    click(cx, "kind-all");
    assert!(shows(cx, "card-Hello"));
}

#[gpui::test]
fn a_narrow_extensions_page_keeps_inside_its_box(cx: &mut TestAppContext) {
    let cx = open(cx);
    cx.simulate_resize(gpui::size(px(960.), px(600.)));
    drag_edge(cx, -5000.);
    click(cx, "ribbon-extensions");
    let canvas = bounds(cx, "canvas-box");
    for part in ["extension-tabs", "card-Hello", "uninstall-Hello"] {
        assert!(bounds(cx, part).right() <= canvas.right(), "{part}");
    }
}

#[gpui::test]
fn an_empty_canvas_says_what_to_do(cx: &mut TestAppContext) {
    start(cx);
    let (viewer, cx) = cx.add_window_view(|window, cx| Viewer::new(font("Helvetica"), window, cx));
    cx.run_until_parked();
    assert!(shows(cx, "empty-canvas"));
    let paths = models(&["Duck.glb"]);
    viewer.update(cx, |viewer, cx| viewer.open_files(paths, cx));
    cx.run_until_parked();
    assert!(!shows(cx, "empty-canvas"));
}

#[gpui::test]
fn the_diagnostics_button_opens_errors_and_the_log(cx: &mut TestAppContext) {
    start(cx);
    let (viewer, cx) = cx.add_window_view(|window, cx| Viewer::new(font("Helvetica"), window, cx));
    cx.run_until_parked();
    assert!(shows(cx, "no-errors") && !shows(cx, "some-errors"));

    let paths = models(&["Duck.glb", "notes.txt"]);
    viewer.update(cx, |viewer, cx| viewer.open_files(paths, cx));
    assert!(shows(cx, "some-errors"));
    click(cx, "diagnostics-button");
    assert!(shows(cx, "diagnostics-page"));
    assert!(shows(cx, "entry-error") && shows(cx, "entry-log"));

    click(cx, "clear-log");
    assert!(!shows(cx, "entry-error") && !shows(cx, "entry-log"));
    assert!(shows(cx, "no-errors"));
    cx.simulate_keystrokes("cmd-w");
    assert!(!shows(cx, "diagnostics-page"));
    cx.simulate_keystrokes("cmd-shift-m");
    assert!(shows(cx, "diagnostics-page"));
}
