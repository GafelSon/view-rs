use gpui::{Modifiers, TestAppContext, VisualTestContext, point, px};

use crate::{services::colors, tests::support::*};

fn assert_full_screen(cx: &mut VisualTestContext, full: bool) {
    cx.run_until_parked();
    assert_eq!(shows(cx, "ICON-Minimize"), full);
    assert_eq!(shows(cx, "ICON-Maximize"), !full);
    assert_eq!(shows(cx, "ICON-Box"), !full, "the ribbon");
}

#[gpui::test]
fn the_button_turns_full_screen_on_and_off(cx: &mut TestAppContext) {
    let cx = open(cx);
    assert_full_screen(cx, false);
    for (icon, full) in [("ICON-Maximize", true), ("ICON-Minimize", false)] {
        let button = cx.debug_bounds(icon).unwrap().center();
        cx.simulate_click(button, Modifiers::none());
        assert_full_screen(cx, full);
    }
}

#[gpui::test]
fn shift_escape_turns_full_screen_on_and_off(cx: &mut TestAppContext) {
    let cx = open(cx);
    for full in [true, false] {
        cx.simulate_keystrokes("shift-escape");
        assert_full_screen(cx, full);
    }
    // Also after the button had the click.
    let button = cx.debug_bounds("ICON-Maximize").unwrap().center();
    cx.simulate_click(button, Modifiers::none());
    cx.simulate_keystrokes("shift-escape");
    assert_full_screen(cx, false);
}

#[gpui::test]
fn the_canvas_edge_moves_over_the_panel(cx: &mut TestAppContext) {
    let cx = open(cx);
    let (canvas, panel) = (bounds(cx, "canvas-box"), bounds(cx, "side-panel"));

    drag_edge(cx, 100.);
    assert_eq!(bounds(cx, "canvas-box").right(), canvas.right() + px(100.));
    assert_eq!(bounds(cx, "side-panel"), panel, "covered, not squeezed");

    drag_edge(cx, 5000.);
    assert_eq!(bounds(cx, "canvas-box").right(), panel.right() - px(8.));

    drag_edge(cx, -5000.);
    let (narrow, wide) = (bounds(cx, "canvas-box"), bounds(cx, "side-panel"));
    let window = cx.update(|window, _| window.viewport_size().width);
    assert_eq!(wide.size.width, window / 2., "no wider than half");
    assert_eq!(wide.left(), narrow.right() + px(8.));
}

#[gpui::test]
fn double_click_on_the_edge_puts_it_back(cx: &mut TestAppContext) {
    let cx = open(cx);
    let canvas = bounds(cx, "canvas-box");
    drag_edge(cx, 150.);
    double_click_edge(cx);
    assert_eq!(bounds(cx, "canvas-box"), canvas);
}

#[gpui::test]
fn the_edge_stays_put_after_the_button_is_released(cx: &mut TestAppContext) {
    let cx = open(cx);
    drag_edge(cx, 100.);
    let canvas = bounds(cx, "canvas-box");
    for x in [200., 900., 1500.] {
        cx.simulate_mouse_move(point(px(x), px(400.)), None, Modifiers::none());
        assert_eq!(bounds(cx, "canvas-box"), canvas);
    }
}

#[gpui::test]
fn the_start_position_pulls_the_edge_gently(cx: &mut TestAppContext) {
    let cx = open(cx);
    let start = bounds(cx, "canvas-box").right();
    // Half way into the magnet the edge goes half as far as the pointer.
    for (by, moved) in [(8., 4.), (-8., -4.), (16., 16.), (40., 40.)] {
        drag_edge(cx, by);
        assert_eq!(bounds(cx, "canvas-box").right(), start + px(moved));
        double_click_edge(cx);
    }
}

#[gpui::test]
fn the_dock_button_closes_and_opens_the_right_panel(cx: &mut TestAppContext) {
    let cx = open(cx);
    let (canvas, panel) = (bounds(cx, "canvas-box"), bounds(cx, "side-panel"));
    let bar = bounds(cx, "status-bar");
    assert_eq!((bar.left(), bar.right()), (panel.left(), panel.right()));
    assert_eq!(bar.bottom(), panel.bottom(), "under the panel only");
    click(cx, "dock-button");
    assert!(!shows(cx, "side-panel") && !shows(cx, "resize-handle"));
    assert!(!shows(cx, "status-bar") && shows(cx, "diagnostics-button"));
    assert!(shows(cx, "ribbon-models"), "not full screen");
    assert_eq!(bounds(cx, "canvas-box").right(), panel.right() - px(8.));
    cx.simulate_keystrokes("cmd-r");
    assert_eq!(bounds(cx, "canvas-box"), canvas);
    // From full screen the button brings the panel back.
    cx.simulate_keystrokes("shift-escape");
    click(cx, "dock-button");
    assert_eq!(bounds(cx, "side-panel"), panel);
}

#[gpui::test]
fn every_theme_has_islands(cx: &mut TestAppContext) {
    let cx = open(cx);
    for theme in cx.update(|_, cx| colors::names(cx)) {
        cx.update(|_, cx| colors::preview(&theme, cx));
        let canvas = bounds(cx, "canvas-box");
        let panel = bounds(cx, "side-panel");
        assert_eq!(panel.left() - canvas.right(), px(8.), "{theme}");
        assert_eq!(panel.bottom() - canvas.bottom(), px(8.), "{theme}");
    }
}
