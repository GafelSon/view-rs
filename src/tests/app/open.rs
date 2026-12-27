use std::path::PathBuf;

use gpui::{ExternalPaths, FileDropEvent, Modifiers, TestAppContext, VisualTestContext, point, px};

use super::show_cube;
use crate::{app::Viewer, models::Camera, tests::support::Folder};

/// A folder holding a one-triangle model and a file that is not a model.
fn sample_files() -> (Folder, PathBuf, PathBuf) {
    let folder = Folder::new();
    let model = folder.write_model("triangle.gltf", r#"{"mesh":0}"#, 3);
    let other = folder.write("notes.txt", "not a model");
    (folder, model, other)
}

fn drop_on_window(cx: &mut VisualTestContext, paths: &[&PathBuf]) {
    let position = point(px(200.0), px(200.0));
    cx.simulate_event(FileDropEvent::Entered {
        position,
        paths: ExternalPaths(paths.iter().map(|p| (*p).clone()).collect()),
    });
    cx.simulate_event(FileDropEvent::Submit { position });
}

#[gpui::test]
fn dropped_files_open_and_bad_ones_keep_the_model(cx: &mut TestAppContext) {
    let (_folder, model, other) = sample_files();
    let (viewer, cx) = show_cube(cx);
    viewer.update(cx, |v, _| v.camera.rotate(30.0, 0.0));

    // The model is picked out from among other files.
    drop_on_window(cx, &[&other, &model]);
    viewer.read_with(cx, |v, _| {
        assert_eq!(v.name, "triangle.gltf");
        assert_eq!(v.camera, Camera::default());
        assert!(v.error.is_none() && v.loading.is_none());
    });

    // The list stays in place for as long as the model is kept.
    let parts = |v: &Viewer| v.model.as_ref().unwrap().parts.as_ptr();
    let shown = viewer.read_with(cx, |v, _| parts(v));
    drop_on_window(cx, &[&other]);
    viewer.read_with(cx, |v, _| {
        assert!(v.error.as_ref().unwrap().contains("notes.txt"));
        assert_eq!(parts(v), shown);
        assert_eq!(v.name, "triangle.gltf");
    });
}

#[gpui::test]
fn the_button_and_shortcut_open_the_chosen_file(cx: &mut TestAppContext) {
    let (_folder, model, _) = sample_files();
    let (viewer, cx) = show_cube(cx);
    let name = |cx: &mut VisualTestContext| viewer.read_with(cx, |v, _| v.name.clone());

    // The button sits in the top left corner.
    cx.simulate_click(point(px(24.0), px(20.0)), Modifiers::default());
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|_| None);
    cx.run_until_parked();
    assert_eq!(name(cx), "Cube");

    cx.simulate_keystrokes("cmd-o");
    cx.simulate_path_prompt_response(|_| Some(vec![model.clone()]));
    cx.run_until_parked();
    assert_eq!(name(cx), "triangle.gltf");
}
