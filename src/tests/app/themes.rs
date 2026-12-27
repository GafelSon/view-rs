use gpui::{Modifiers, TestAppContext, VisualTestContext, point};

use crate::{
    services::{colors, extensions::Folders},
    tests::support::*,
};

#[gpui::test]
fn a_theme_is_previewed_then_kept_or_dropped(cx: &mut TestAppContext) {
    let cx = open(cx);
    let first = theme_name(cx);
    for (last_key, kept) in [("escape", false), ("enter", true)] {
        cx.simulate_keystrokes("cmd-k cmd-t");
        cx.run_until_parked();
        assert!(shows(cx, "theme-selector"));
        cx.simulate_input("gruvbox light");
        assert!(theme_name(cx).starts_with("Gruvbox Light"), "preview");
        cx.simulate_keystrokes(last_key);
        assert_eq!(theme_name(cx) != first, kept);
        assert!(!shows(cx, "theme-selector"));
    }
}

#[gpui::test]
fn the_marked_theme_is_scrolled_into_sight(cx: &mut TestAppContext) {
    let cx = open(cx);
    cx.simulate_keystrokes("cmd-k cmd-t");
    for _ in 0..30 {
        cx.simulate_keystrokes("down");
    }
    cx.run_until_parked();
    let list = bounds(cx, "theme-list");
    let last = bounds(cx, "theme-One Light");
    assert!(last.top() >= list.top() && last.bottom() <= list.bottom());
}

#[gpui::test]
fn extensions_can_be_uninstalled_and_installed_again(cx: &mut TestAppContext) {
    let cx = open(cx);
    let click = |cx: &mut VisualTestContext, name| {
        let at = bounds(cx, name).center();
        cx.simulate_click(at, Modifiers::none());
        cx.run_until_parked();
    };
    let has_ayu = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| colors::names(cx).iter().any(|n| n == "Ayu Dark"))
    };
    let tab = |cx: &mut VisualTestContext, at: f32| {
        let tabs = bounds(cx, "extension-tabs");
        let at = point(tabs.left() + tabs.size.width * at, tabs.center().y);
        cx.simulate_click(at, Modifiers::none());
        cx.run_until_parked();
    };
    click(cx, "ribbon-extensions");

    tab(cx, 0.9); // Not Installed
    assert!(!shows(cx, "card-Ayu"));
    tab(cx, 0.1); // All
    click(cx, "uninstall-Ayu");
    assert!(shows(cx, "install-Ayu"));
    assert!(!has_ayu(cx));
    tab(cx, 0.9);
    assert!(shows(cx, "card-Ayu") && !shows(cx, "card-One"));
    tab(cx, 0.45); // Installed
    assert!(!shows(cx, "card-Ayu") && shows(cx, "card-One"));

    tab(cx, 0.9);
    click(cx, "install-Ayu");
    assert!(has_ayu(cx));
    assert!(shows(cx, "theme-selector"), "offered at once");
    assert!(
        Folders::of_the_app()
            .catalog
            .join("ayu-theme/extension.toml")
            .is_file()
    );
}
