//! The menu bar of macOS. It shows the keys bound at the time it is set.

use gpui::{Menu, MenuItem};
use ui::App;

use super::{
    CloseFile, OpenDiagnostics, OpenExtensions, OpenFiles, OpenKeymap, Quit, ToggleFilePicker,
    ToggleFullScreen, ToggleRightDock, ToggleThemeSelector,
};

/// To be called again after the keys have changed.
pub fn set(cx: &mut App) {
    cx.set_menus([
        // macOS names this one after the program.
        Menu::new("GafView").items([
            MenuItem::action("Keymap…", OpenKeymap),
            MenuItem::action("Select Theme…", ToggleThemeSelector),
            MenuItem::action("Extensions", OpenExtensions),
            MenuItem::separator(),
            MenuItem::action("Quit GafView", Quit),
        ]),
        Menu::new("File").items([
            MenuItem::action("Open Local Files…", OpenFiles),
            MenuItem::action("Recent Files", ToggleFilePicker),
            MenuItem::separator(),
            MenuItem::action("Close", CloseFile),
        ]),
        Menu::new("View").items([
            MenuItem::action("Toggle Full Screen", ToggleFullScreen),
            MenuItem::action("Toggle Right Dock", ToggleRightDock),
            MenuItem::separator(),
            MenuItem::action("Diagnostics", OpenDiagnostics),
        ]),
    ]);
}
