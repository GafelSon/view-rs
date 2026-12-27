use gpui::{Modifiers, TestAppContext, VisualTestContext, point, px};

use crate::{
    app::{self},
    tests::support::*,
};

#[gpui::test]
fn the_keymap_changes_the_keys_of_a_command(cx: &mut TestAppContext) {
    let cx = open(cx);
    cx.simulate_keystrokes("cmd-k cmd-s");
    assert!(shows(cx, "keymap-page"));

    // A key that types is refused, and keys recorded do nothing else.
    click(cx, "edit-ToggleRightDock");
    cx.simulate_keystrokes("j cmd-w");
    assert!(shows(cx, "keys-window") && shows(cx, "keymap-page"));
    // Three are one too many, so the last starts over.
    cx.simulate_keystrokes("cmd-w cmd-j");
    click(cx, "save-keys");
    assert!(!shows(cx, "keys-window"));
    cx.simulate_keystrokes("cmd-r");
    assert!(shows(cx, "side-panel"), "the old keys are gone");
    cx.simulate_keystrokes("cmd-j");
    assert!(!shows(cx, "side-panel"));

    // Keys of another command are marked.
    click(cx, "edit-OpenFiles");
    cx.simulate_keystrokes("cmd-j enter");
    assert!(shows(cx, "conflict-OpenFiles") && shows(cx, "conflict-ToggleRightDock"));
    click(cx, "edit-OpenFiles");
    click(cx, "reset-one");
    assert!(!shows(cx, "conflict-ToggleRightDock"));

    click(cx, "edit-OpenFiles");
    cx.simulate_keystrokes("escape");
    assert!(!shows(cx, "keys-window"));
}

#[gpui::test]
fn changed_keys_are_kept_in_a_file(cx: &mut TestAppContext) {
    start(cx);
    let store = models(&["keymap.toml"]).remove(0);
    std::fs::write(&store, "Quit = []\n").unwrap();
    cx.update(|cx| {
        let quit = app::keys::COMMANDS.iter().find(|c| c.id == "Quit").unwrap();
        app::keys::remember_in(store.clone(), cx);
        assert!(app::keys::of(quit, cx).is_empty());
        app::keys::set(quit, Some(vec!["cmd-j".into()]), cx).unwrap();
        app::keys::remember_in(store.clone(), cx);
        assert_eq!(app::keys::of(quit, cx), ["cmd-j"]);
    });
}

#[gpui::test]
fn the_menu_bar_has_app_file_and_view(cx: &mut TestAppContext) {
    let cx = open(cx);
    let menus = cx.update(|_, cx| cx.get_menus().unwrap_or_default());
    let names: Vec<_> = menus.iter().map(|menu| menu.name.to_string()).collect();
    assert_eq!(names, ["GafView", "File", "View"]);
    // Its items do what the keys do.
    for item in &menus[2].items {
        if let gpui::MenuItem::Action { name, action, .. } = item
            && name.as_ref() == "Toggle Right Dock"
        {
            let action = action.boxed_clone();
            cx.update(|window, cx| window.dispatch_action(action, cx));
        }
    }
    cx.run_until_parked();
    assert!(!shows(cx, "side-panel"));
}

#[gpui::test]
fn the_app_menu_opens_themes_and_extensions(cx: &mut TestAppContext) {
    let cx = open(cx);
    let click = |cx: &mut VisualTestContext, name| {
        let at = bounds(cx, name).center();
        cx.simulate_click(at, Modifiers::none());
        cx.run_until_parked();
    };
    click(cx, "app-menu");
    click(cx, "MENU_ITEM-Themes…");
    assert!(shows(cx, "theme-selector"));
    click(cx, "install-themes");
    assert!(!shows(cx, "theme-selector"));
    assert!(shows(cx, "extensions-page"));
    click(cx, "ribbon-models");
    click(cx, "app-menu");
    click(cx, "MENU_ITEM-Extensions");
    assert!(shows(cx, "extensions-page"));

    // By keys, and a click elsewhere puts the list away.
    click(cx, "ribbon-models");
    click(cx, "app-menu");
    // The menu takes the keys two frames after it opens.
    for _ in 0..2 {
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
    cx.simulate_keystrokes("down enter");
    cx.run_until_parked();
    assert!(shows(cx, "theme-selector"));
    cx.simulate_click(point(px(10.), px(500.)), Modifiers::none());
    cx.run_until_parked();
    assert!(!shows(cx, "theme-selector"));
}
