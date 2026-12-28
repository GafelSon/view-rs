use std::{path::PathBuf, sync::Arc};

use gpui::{
    Bounds, Entity, Modifiers, MouseButton, ScrollDelta, ScrollEvent, TestAppContext,
    VisualTestContext, font, point, px, size,
};

use crate::{
    app::{ToggleRightDock, Traced, Viewer, stretched},
    models::{Camera, Light, journal::Journal},
    services::{
        colors,
        extensions::{self, Folders},
    },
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

#[gpui::test]
fn the_grid_is_off_until_its_extension_is_installed(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    open_files(&viewer, models(&["Duck.glb"]), cx);
    let folders = cx.update(|_, cx| cx.global::<Folders>().clone());
    assert!(!folders.has("grid"));

    viewer.update_in(cx, |viewer, window, cx| {
        viewer.install(&folders.catalog.join("grid"), window, cx)
    });
    cx.run_until_parked();
    assert!(folders.has("grid"));
    assert_eq!(drawn(&viewer, cx), (2, true), "drawn again with the grid");

    let grid = extensions::read(&folders.installed)
        .into_iter()
        .flatten()
        .find(|extension| extension.name == "Grid")
        .unwrap();
    viewer.update_in(cx, |viewer, window, cx| viewer.uninstall(&grid, window, cx));
    cx.run_until_parked();
    assert!(!folders.has("grid"));
    assert_eq!(drawn(&viewer, cx), (3, true), "drawn again without it");
}

#[gpui::test]
fn the_processor_details_come_and_go_with_their_extension(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    open_files(&viewer, models(&["Duck.glb"]), cx);
    assert!(!shows(cx, "processor"));
    let folders = cx.update(|_, cx| cx.global::<Folders>().clone());

    viewer.update_in(cx, |viewer, window, cx| {
        viewer.install(&folders.catalog.join("processor"), window, cx)
    });
    cx.run_until_parked();
    assert!(shows(cx, "processor"));
    assert!(viewer.read_with(cx, |viewer, _| viewer.drawing.last.is_some()));

    let installed = extensions::read(&folders.installed)
        .into_iter()
        .flatten()
        .find(|extension| extension.name == "Processor")
        .unwrap();
    viewer.update_in(cx, |viewer, window, cx| {
        viewer.uninstall(&installed, window, cx)
    });
    cx.run_until_parked();
    assert!(viewer.read_with(cx, |viewer, _| viewer.usage.is_none()));
    assert!(!shows(cx, "processor"));
}

#[cfg(target_os = "macos")]
#[gpui::test]
fn the_opengl_extension_changes_who_draws(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    open_files(&viewer, models(&["Duck.glb"]), cx);
    let folders = cx.update(|_, cx| cx.global::<Folders>().clone());
    let renderer =
        |cx: &mut VisualTestContext| viewer.read_with(cx, |viewer, _| viewer.drawing.renderer());
    assert_eq!(renderer(cx), "CPU");

    viewer.update_in(cx, |viewer, window, cx| {
        viewer.install(&folders.catalog.join("opengl"), window, cx)
    });
    cx.run_until_parked();
    assert_eq!(renderer(cx), "OpenGL");
    assert_eq!(drawn(&viewer, cx), (2, true));

    let installed = extensions::read(&folders.installed)
        .into_iter()
        .flatten()
        .find(|extension| extension.name == "OpenGL")
        .unwrap();
    viewer.update_in(cx, |viewer, window, cx| {
        viewer.uninstall(&installed, window, cx)
    });
    cx.run_until_parked();
    assert_eq!(renderer(cx), "CPU");
    assert_eq!(drawn(&viewer, cx), (3, true));
}

#[gpui::test]
fn cards_are_minimized_and_dragged_to_another_place(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    open_files(&viewer, models(&["Duck.glb"]), cx);
    let folders = cx.update(|_, cx| cx.global::<Folders>().clone());
    viewer.update_in(cx, |viewer, window, cx| {
        viewer.install(&folders.catalog.join("processor"), window, cx)
    });
    let top = |cx: &mut VisualTestContext, name| bounds(cx, name).top();
    assert!(top(cx, "section-model") < top(cx, "section-processor"));

    let open = bounds(cx, "section-processor").size.height;
    click(cx, "minimize-processor");
    assert!(bounds(cx, "section-processor").size.height < open / 2.);
    click(cx, "minimize-processor");
    assert_eq!(bounds(cx, "section-processor").size.height, open);

    let from = bounds(cx, "heading-processor").center();
    let to = bounds(cx, "section-model").center();
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    assert!(top(cx, "section-processor") < top(cx, "section-model"));
}

#[gpui::test]
fn the_navigator_looks_zooms_moves_and_comes_back(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    open_files(&viewer, models(&["Duck.glb"]), cx);
    assert!(!shows(cx, "compass"));
    let folders = cx.update(|_, cx| cx.global::<Folders>().clone());
    viewer.update_in(cx, |viewer, window, cx| {
        viewer.install(&folders.catalog.join("navigator"), window, cx)
    });
    let camera = |cx: &mut VisualTestContext| viewer.read_with(cx, |viewer, _| viewer.camera);
    let start = Camera::default();

    let buttons = bounds(cx, "navigator-buttons");
    let canvas = bounds(cx, "canvas-box");
    // Inside the canvas's own one-pixel border.
    assert_eq!(
        buttons.right(),
        canvas.right() - px(1.),
        "attached to the right"
    );

    click(cx, "axis-Z");
    let mut above = start;
    above.look(0.0, 90.0);
    assert_eq!(
        camera(cx),
        above,
        "from straight above, and not turned by the click"
    );

    let drag = |cx: &mut VisualTestContext, name| {
        let from = bounds(cx, name).center();
        let to = point(from.x - px(20.), from.y - px(40.));
        cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    };
    drag(cx, "navigator-zoom");
    assert!(camera(cx).zoom > 1.0);
    assert_eq!(camera(cx).yaw, above.yaw);
    drag(cx, "navigator-pan");
    let [right, down] = camera(cx).pan;
    assert!(right < 0.0 && down < 0.0);

    click(cx, "navigator-lens");
    assert_eq!(camera(cx).perspective, Some(true));
    click(cx, "navigator-home");
    assert_eq!(camera(cx), start);
}

#[gpui::test]
fn dragging_with_the_wheel_pressed_moves_the_model(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    open_files(&viewer, models(&["Duck.glb"]), cx);
    let camera = |cx: &mut VisualTestContext| viewer.read_with(cx, |viewer, _| viewer.camera);
    let from = bounds(cx, "canvas-box").center();
    let to = point(from.x + px(30.), from.y + px(20.));
    cx.simulate_mouse_down(from, MouseButton::Middle, Modifiers::none());
    cx.simulate_mouse_move(to, MouseButton::Middle, Modifiers::none());
    cx.simulate_mouse_up(to, MouseButton::Middle, Modifiers::none());

    let [right, down] = camera(cx).pan;
    assert!(right > 0.0 && down > 0.0);
    assert_eq!(camera(cx).yaw, Camera::default().yaw, "moved, not turned");
    cx.simulate_mouse_move(from, None, Modifiers::none());
    assert_eq!(camera(cx).pan, [right, down], "let go");
}

#[gpui::test]
fn the_inspector_tells_what_the_model_is_made_of(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    open_files(&viewer, models(&["Duck.glb"]), cx);
    assert!(!shows(cx, "inspector"));
    let folders = cx.update(|_, cx| cx.global::<Folders>().clone());
    viewer.update_in(cx, |viewer, window, cx| {
        viewer.install(&folders.catalog.join("inspector"), window, cx)
    });
    cx.run_until_parked();
    assert!(shows(cx, "inspector"));
    viewer.read_with(cx, |viewer, _| {
        let model = viewer.current_model().unwrap();
        assert_eq!((model.triangles(), model.vertices()), (1, 3));
        assert_eq!(model.extent(), [1.0, 1.0, 0.0]);
    });
    assert_eq!(crate::ui::inspector::grouped(1234567), "1 234 567");
}

#[gpui::test]
fn the_textures_card_hides_and_shows_them(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    let folder = Folder::new();
    let path = folder.write_model("Duck.gltf", r#"{"mesh":0}"#, 3);
    open_files(&viewer, vec![path], cx);
    let folders = cx.update(|_, cx| cx.global::<Folders>().clone());
    viewer.update_in(cx, |viewer, window, cx| {
        viewer.install(&folders.catalog.join("textures"), window, cx)
    });
    cx.run_until_parked();
    // A model without textures says so, and has nothing to hide.
    assert!(shows(cx, "section-textures"));
    assert!(!shows(cx, "toggle-textures"));

    let installed = extensions::read(&folders.installed)
        .into_iter()
        .flatten()
        .find(|extension| extension.name == "Textures")
        .unwrap();
    viewer.update(cx, |viewer, _| viewer.camera.plain = true);
    viewer.update_in(cx, |viewer, window, cx| {
        viewer.uninstall(&installed, window, cx)
    });
    cx.run_until_parked();
    assert!(!shows(cx, "section-textures"));
    assert!(!viewer.read_with(cx, |viewer, _| viewer.camera.plain));
}

#[gpui::test]
fn the_lights_card_changes_the_light_until_uninstalled(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    open_files(&viewer, models(&["Duck.glb"]), cx);
    let folders = cx.update(|_, cx| cx.global::<Folders>().clone());
    viewer.update_in(cx, |viewer, window, cx| {
        viewer.install(&folders.catalog.join("lights"), window, cx)
    });
    let light = |cx: &mut VisualTestContext| viewer.read_with(cx, |v, _| v.camera.light);
    let before = drawn(&viewer, cx).0;

    click(cx, "strength-more");
    assert_eq!(light(cx).strength, 75);
    assert_eq!(drawn(&viewer, cx).0, before + 1, "drawn in the new light");
    cx.simulate_keystrokes("f");
    assert_eq!(light(cx).strength, 75, "the starting view keeps the light");
    click(cx, "reset-light");
    assert_eq!(light(cx), Light::default());

    click(cx, "turn-more");
    let installed = extensions::read(&folders.installed)
        .into_iter()
        .flatten()
        .find(|extension| extension.name == "Lights")
        .unwrap();
    viewer.update_in(cx, |viewer, window, cx| {
        viewer.uninstall(&installed, window, cx)
    });
    assert_eq!(light(cx), Light::default());
}

#[gpui::test]
fn a_traced_picture_stays_until_the_view_changes(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    open_files(&viewer, models(&["Duck.glb"]), cx);
    let folders = cx.update(|_, cx| cx.global::<Folders>().clone());
    viewer.update_in(cx, |viewer, window, cx| {
        viewer.install(&folders.catalog.join("raytracing"), window, cx)
    });
    let done = |cx: &mut VisualTestContext| {
        viewer.read_with(cx, |v, _| matches!(v.drawing.traced(), Traced::Done(_)))
    };
    let before = drawn(&viewer, cx).0;

    click(cx, "trace");
    assert!(done(cx));
    assert_eq!(drawn(&viewer, cx), (before, true), "not drawn over");

    viewer.update(cx, |viewer, cx| {
        viewer.camera.rotate(10.0, 0.0);
        cx.notify();
    });
    cx.run_until_parked();
    assert!(!done(cx));
    assert_eq!(drawn(&viewer, cx), (before + 1, true), "live again");
}

#[gpui::test]
fn a_blueprint_view_turns_the_canvas_to_it(cx: &mut TestAppContext) {
    let (viewer, cx) = viewer(cx);
    open_files(&viewer, models(&["Duck.glb"]), cx);
    assert!(!shows(cx, "blueprint"));
    let folders = cx.update(|_, cx| cx.global::<Folders>().clone());
    viewer.update_in(cx, |viewer, window, cx| {
        viewer.install(&folders.catalog.join("blueprint"), window, cx)
    });
    cx.run_until_parked();

    click(cx, "view-Right");
    let camera = viewer.read_with(cx, |viewer, _| viewer.camera);
    let mut right = Camera::default();
    right.look(-90.0, 0.0);
    right.perspective = Some(false);
    assert_eq!(camera, right);

    // The drawing stays inside its card, and the card inside the panel.
    let card = cx.debug_bounds("section-blueprint").unwrap();
    let drawing = cx.debug_bounds("drawing").unwrap();
    let panel = cx.debug_bounds("side-panel").unwrap();
    assert!(drawing.size.height <= gpui::px(280.), "{drawing:?}");
    assert!(card.contains(&drawing.origin) && card.contains(&drawing.bottom_right()));
    assert!(card.right() <= panel.right(), "{card:?} {panel:?}");

    // A click on the drawing turns back to it.
    viewer.update(cx, |viewer, _| viewer.camera.look(20.0, 10.0));
    click(cx, "drawing");
    assert_eq!(viewer.read_with(cx, |viewer, _| viewer.camera), right);

    // All six sides are on the cube.
    for face in [
        "view-Front",
        "view-Back",
        "view-Left",
        "view-Top",
        "view-Bottom",
    ] {
        click(cx, face);
    }
    let pitch_down = viewer.read_with(cx, |viewer, _| viewer.camera);
    let mut bottom = right;
    bottom.look(0.0, -90.0);
    assert_eq!(pitch_down, bottom);

    // It takes the whole window, and gives it back.
    click(cx, "expand-blueprint");
    assert!(shows(cx, "blueprint-full"));
    assert!(!shows(cx, "side-panel"));
    click(cx, "view-Right");
    assert_eq!(viewer.read_with(cx, |viewer, _| viewer.camera), right);
    click(cx, "close-blueprint");
    assert!(!shows(cx, "blueprint-full"));
    assert!(shows(cx, "side-panel"));

    click(cx, "expand-blueprint");
    cx.simulate_keystrokes("shift-escape");
    assert!(!shows(cx, "blueprint-full"));
    assert!(shows(cx, "side-panel"), "not full screen either");
}
