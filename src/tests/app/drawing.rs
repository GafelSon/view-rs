use std::{path::PathBuf, sync::Arc};

use gpui::{
    Bounds, Entity, Modifiers, MouseButton, ScrollDelta, ScrollEvent, TestAppContext,
    VisualTestContext, font, point, px, size,
};

use crate::{
    app::{ToggleRightDock, Viewer, stretched},
    models::{Camera, journal::Journal},
    services::colors,
    tests::support::*,
};

fn viewer(cx: &mut TestAppContext) -> (Entity<Viewer>, &mut VisualTestContext) {
    start(cx);
    cx.add_window_view(|window, cx| Viewer::new(font("Helvetica"), window, cx))
}

fn open_files(viewer: &Entity<Viewer>, paths: Vec<PathBuf>, cx: &mut VisualTestContext) {
    viewer.update(cx, |viewer, cx| viewer.open_files(paths, cx));
    cx.run_until_parked();
}

/// How many pictures were drawn, and whether one is kept.
fn drawn(viewer: &Entity<Viewer>, cx: &mut VisualTestContext) -> (usize, bool) {
    viewer.update(cx, |viewer, _| {
        (viewer.drawing.count, viewer.drawing.holds_picture())
    })
}

#[gpui::test]
fn a_model_is_drawn_once_until_the_canvas_changes(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    open_files(&viewer, models(&["Duck.glb"]), cx);
    assert_eq!(drawn(&viewer, cx), (1, true));

    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert_eq!(drawn(&viewer, cx), (1, true), "nothing changed");

    drag_edge(cx, 80.);
    cx.run_until_parked();
    let (count, kept) = drawn(&viewer, cx);
    assert!(count > 1 && kept, "drawn for the new size");
}

#[gpui::test]
fn dragging_the_edge_stretches_the_picture_until_it_is_dropped(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    open_files(&viewer, models(&["Duck.glb"]), cx);
    assert_eq!(drawn(&viewer, cx), (1, true));

    let from = bounds(cx, "resize-handle").center();
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    for by in [40., 80.] {
        let to = point(from.x + px(by), from.y);
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        cx.run_until_parked();
        assert_eq!(
            drawn(&viewer, cx),
            (1, true),
            "no draw while the edge moves"
        );
    }

    let to = point(from.x + px(80.), from.y);
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(
        drawn(&viewer, cx),
        (2, true),
        "drawn once at the new size after the drag"
    );
}

#[test]
fn a_stretched_picture_scales_around_the_center() {
    let place = Bounds::new(point(100., 50.), size(200., 100.));
    let moved = stretched(place, [400, 400], [600, 600]);
    assert_eq!(moved, Bounds::new(point(150., 75.), size(300., 150.)));
}

#[gpui::test]
fn mouse_and_keys_move_the_camera(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    open_files(&viewer, models(&["Duck.glb"]), cx);
    let start = Camera::default();
    let camera = |cx: &mut VisualTestContext| viewer.read_with(cx, |viewer, _| viewer.camera);
    let none = Modifiers::default();

    // Moving without the button does nothing.
    let center = bounds(cx, "canvas-box").center();
    cx.simulate_mouse_move(center, None, none);
    assert_eq!(camera(cx), start);

    cx.simulate_mouse_down(center, MouseButton::Left, none);
    let dragged = point(center.x + px(40.), center.y + px(10.));
    cx.simulate_mouse_move(dragged, MouseButton::Left, none);
    let mut turned = start;
    turned.rotate(40.0, 10.0);
    assert_eq!(camera(cx), turned);
    cx.run_until_parked();
    assert_eq!(
        drawn(&viewer, cx),
        (2, true),
        "preview drawn while dragging"
    );

    cx.simulate_mouse_up(dragged, MouseButton::Left, none);
    cx.run_until_parked();
    assert_eq!(drawn(&viewer, cx), (3, true), "full picture after release");

    cx.simulate_event(ScrollEvent {
        position: center,
        delta: ScrollDelta::Pixels(point(px(0.), px(80.))),
        ..Default::default()
    });
    let mut zoomed = turned;
    zoomed.zoom(80.0);
    assert_eq!(camera(cx), zoomed);
    cx.run_until_parked();
    assert_eq!(drawn(&viewer, cx), (4, true), "drawn at the new zoom");

    cx.simulate_keystrokes("f");
    assert_eq!(camera(cx), start);
    cx.run_until_parked();
    assert_eq!(drawn(&viewer, cx), (5, true), "drawn at the starting view");

    // A new model starts from the starting view too.
    viewer.update(cx, |viewer, _| viewer.camera.rotate(30.0, 0.0));
    open_files(&viewer, models(&["Other.glb"]), cx);
    assert_eq!(camera(cx), start);
}

#[gpui::test]
fn closing_a_model_frees_it_and_its_picture(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    open_files(&viewer, models(&["Duck.glb"]), cx);
    let model = viewer.update(cx, |viewer, _| {
        Arc::downgrade(viewer.current_model().unwrap())
    });

    cx.simulate_keystrokes("cmd-w");
    cx.run_until_parked();
    assert!(model.upgrade().is_none());
    assert!(!drawn(&viewer, cx).1);
}

#[gpui::test]
fn a_model_shown_in_part_is_reported(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    let folder = Folder::new();
    folder.write("t.bin", bytes(&TRIANGLE));
    let path = folder.write(
        "Duck.gltf",
        r#"{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],
        "meshes":[{"primitives":[{"attributes":{"POSITION":0,"TEXCOORD_0":1},"material":0}]}],
        "materials":[{"pbrMetallicRoughness":{"baseColorTexture":{"index":0}}}],
        "textures":[{"source":0}],"images":[{"uri":"missing.png"}],
        "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3",
          "min":[0,0,0],"max":[1,1,0]},
          {"bufferView":0,"componentType":5126,"count":3,"type":"VEC2"}],
        "bufferViews":[{"buffer":0,"byteLength":36}],
        "buffers":[{"uri":"t.bin","byteLength":36}]}"#,
    );
    open_files(&viewer, vec![path], cx);

    assert_eq!(drawn(&viewer, cx), (1, true));
    cx.update(|_, cx| {
        let entries = &cx.global::<Journal>().entries;
        assert!(
            entries
                .iter()
                .any(|entry| entry.error && entry.text.contains("texture"))
        );
    });
}

#[gpui::test]
fn a_loading_model_says_so_and_waits_in_the_background(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    let paths = models(&["Duck.glb"]);
    viewer.update(cx, |viewer, cx| viewer.open_files(paths, cx));

    assert_eq!(
        viewer.update(cx, |viewer, _| viewer.canvas_text().unwrap().0),
        "Loading Duck.glb…"
    );
    assert_eq!(drawn(&viewer, cx), (0, false));

    cx.dispatch_action(ToggleRightDock);
    assert!(
        !viewer.update(cx, |viewer, _| viewer.right_open),
        "the window answered"
    );

    cx.run_until_parked();
    assert_eq!(viewer.update(cx, |viewer, _| viewer.canvas_text()), None);
    assert_eq!(drawn(&viewer, cx), (1, true));
}

#[gpui::test]
fn a_theme_change_keeps_the_model_and_its_picture(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    open_files(&viewer, models(&["Duck.glb"]), cx);
    let first = theme_name(cx);
    let other = cx.update(|_, cx| {
        colors::names(cx)
            .into_iter()
            .find(|name| *name != first)
            .unwrap()
    });
    cx.update(|_, cx| colors::preview(&other, cx));
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();

    assert_eq!(theme_name(cx), other);
    assert_eq!(
        drawn(&viewer, cx),
        (1, true),
        "the new background shows through"
    );
}

#[gpui::test]
fn a_damaged_model_says_why(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    let folder = Folder::new();
    open_files(&viewer, vec![folder.write("Duck.glb", "not a model")], cx);

    let text = viewer.update(cx, |viewer, _| viewer.canvas_text().unwrap().0);
    assert!(text.starts_with("Could not load Duck.glb: "), "{text}");
    assert_eq!(drawn(&viewer, cx), (0, false));
}
