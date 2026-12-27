use gpui::{Modifiers, TestAppContext, VisualTestContext, font};

use crate::{
    app::{KEEP, Viewer},
    services::recent,
    tests::support::*,
};

#[gpui::test]
fn the_file_button_lists_searches_and_closes_files(cx: &mut TestAppContext) {
    start(cx);
    let (viewer, cx) = cx.add_window_view(|window, cx| Viewer::new(font("Helvetica"), window, cx));
    let paths = models(&["Duck.glb", "Lamp.gltf", "notes.txt"]);
    viewer.update(cx, |viewer, cx| viewer.open_files(paths, cx));

    click(cx, "file-button");
    assert!(shows(cx, "open-Duck.glb") && shows(cx, "open-Lamp.gltf"));
    assert!(!shows(cx, "open-notes.txt"), "only models");

    cx.simulate_input("lam");
    assert!(shows(cx, "open-Lamp.gltf") && !shows(cx, "open-Duck.glb"));
    cx.simulate_keystrokes("enter");
    assert!(!shows(cx, "file-picker"));

    // Closed here, a file stays among the recent ones.
    click(cx, "file-button");
    let row = bounds(cx, "open-Duck.glb").center();
    cx.simulate_mouse_move(row, None, Modifiers::none());
    click(cx, "remove-Duck.glb");
    assert!(shows(cx, "recent-Duck.glb") && !shows(cx, "open-Duck.glb"));
    let row = bounds(cx, "recent-Duck.glb").center();
    cx.simulate_mouse_move(row, None, Modifiers::none());
    click(cx, "remove-Duck.glb");
    assert!(!shows(cx, "recent-Duck.glb"));

    // The button closes what it opened, and so does a press elsewhere.
    click(cx, "file-button");
    assert!(!shows(cx, "file-picker"));
    click(cx, "file-button");
    click(cx, "canvas-box");
    assert!(!shows(cx, "file-picker"));
}

#[gpui::test]
fn a_model_that_was_left_stays_loaded_for_a_while(cx: &mut TestAppContext) {
    start(cx);
    let (viewer, cx) = cx.add_window_view(|window, cx| Viewer::new(font("Helvetica"), window, cx));
    let paths = models(&["Duck.glb", "Lamp.glb"]);
    let (duck, lamp) = (paths[0].clone(), paths[1].clone());
    let open = |cx: &mut VisualTestContext, path: &std::path::PathBuf| {
        let path = path.clone();
        viewer.update(cx, |viewer, cx| viewer.open_files(vec![path], cx));
        cx.run_until_parked();
    };
    let wait = |cx: &mut VisualTestContext, time| {
        cx.executor().advance_clock(time);
        cx.run_until_parked();
    };
    let held = |cx: &mut VisualTestContext| viewer.update(cx, |viewer, _| viewer.held_paths());
    let short = std::time::Duration::from_secs(1);

    open(cx, &duck);
    open(cx, &lamp);
    wait(cx, KEEP - short);
    assert_eq!(held(cx), [lamp.clone(), duck.clone()]);
    // Going back stops its clock and starts the other's.
    open(cx, &duck);
    wait(cx, short * 2);
    assert_eq!(held(cx), [duck.clone(), lamp.clone()]);
    wait(cx, KEEP);
    assert_eq!(held(cx), std::slice::from_ref(&duck), "the shown one stays");

    cx.simulate_keystrokes("cmd-w");
    assert!(held(cx).is_empty());
}

#[gpui::test]
fn a_dropped_model_opens(cx: &mut TestAppContext) {
    start(cx);
    let (viewer, cx) = cx.add_window_view(|window, cx| Viewer::new(font("Helvetica"), window, cx));
    // On the box, and on the panel beside it.
    for (part, name) in [("canvas-box", "Duck.glb"), ("side-panel", "Lamp.glb")] {
        let position = bounds(cx, part).center();
        let paths = gpui::ExternalPaths(models(&[name]).into_iter().collect());
        cx.simulate_event(gpui::FileDropEvent::Entered { position, paths });
        cx.simulate_event(gpui::FileDropEvent::Submit { position });
        cx.run_until_parked();
        let held = viewer.update(cx, |viewer, _| viewer.held_paths());
        assert!(held[0].ends_with(name), "dropped on {part}");
    }
}

#[gpui::test]
fn the_welcome_page_and_the_empty_panel_open_files(cx: &mut TestAppContext) {
    start(cx);
    let paths = models(&["Duck.glb", "Lamp.glb"]);
    cx.update(|cx| {
        for path in &paths {
            recent::remember(path, cx).unwrap();
        }
    });
    let (viewer, cx) = cx.add_window_view(|window, cx| Viewer::new(font("Helvetica"), window, cx));
    cx.run_until_parked();
    let held = |cx: &mut VisualTestContext| viewer.update(cx, |viewer, _| viewer.held_paths());
    assert!(shows(cx, "welcome-recent-1") && shows(cx, "empty-panel"));
    // Newest first.
    cx.simulate_keystrokes("cmd-2");
    assert_eq!(held(cx), std::slice::from_ref(&paths[0]));
    assert!(!shows(cx, "empty-panel") && !shows(cx, "empty-canvas"));

    cx.simulate_keystrokes("cmd-w");
    click(cx, "welcome-recent-0");
    assert!(held(cx).contains(&paths[0]));
    cx.simulate_keystrokes("cmd-w");
    click(cx, "panel-recent");
    assert!(shows(cx, "file-picker"));
    cx.simulate_keystrokes("escape");
    click(cx, "start-extensions");
    assert!(shows(cx, "extensions-page"));
}
