//! Every command of the app with its keys, and the keys the user has changed.

use std::{collections::BTreeMap, path::PathBuf};

use gpui::{Action, Global, KeyBinding, Keystroke, OperatingSystem};
use ui::App;

use super::{
    CloseFile, OpenDiagnostics, OpenExtensions, OpenFiles, OpenKeymap, OpenRecent1, OpenRecent2,
    OpenRecent3, OpenRecent4, OpenRecent5, Quit, ToggleFilePicker, ToggleFullScreen,
    ToggleRightDock, ToggleThemeSelector, menus,
};
use crate::models::journal;

pub struct Command {
    /// What it is kept under in the file.
    pub id: &'static str,
    pub name: &'static str,
    /// As in Zed, where Zed has the command.
    defaults: &'static [&'static str],
    action: fn() -> Box<dyn Action>,
}

macro_rules! command {
    ($action:ident, $name:literal, $defaults:expr) => {
        Command {
            id: stringify!($action),
            name: $name,
            defaults: &$defaults,
            action: || Box::new($action),
        }
    };
}

pub const COMMANDS: &[Command] = &[
    command!(OpenFiles, "Open local files", ["cmd-o"]),
    command!(ToggleFilePicker, "Show recent files", ["alt-cmd-o"]),
    command!(CloseFile, "Close file or page", ["cmd-w"]),
    command!(ToggleFullScreen, "Toggle full screen", ["shift-escape"]),
    command!(ToggleRightDock, "Toggle right dock", ["cmd-r", "cmd-alt-b"]),
    command!(OpenExtensions, "Open extensions", ["cmd-shift-x"]),
    command!(OpenDiagnostics, "Open diagnostics", ["cmd-shift-m"]),
    command!(OpenKeymap, "Open keymap", ["cmd-k cmd-s"]),
    command!(ToggleThemeSelector, "Select theme", ["cmd-k cmd-t"]),
    command!(Quit, "Quit", ["cmd-q"]),
];

/// The keys that are not the default ones. Without any, a command has none.
#[derive(Default)]
pub struct Keymap {
    changed: BTreeMap<String, Vec<String>>,
    /// Without one, changes are not kept after the app quits.
    store: Option<PathBuf>,
}

impl Global for Keymap {}

/// The keystrokes of `keys`, if all of them can be read.
pub fn parse(keys: &str) -> Option<Vec<Keystroke>> {
    let strokes: Option<Vec<_>> = keys
        .split_whitespace()
        .map(|stroke| Keystroke::parse_with_os(stroke, OperatingSystem::Mac).ok())
        .collect();
    strokes.filter(|strokes| !strokes.is_empty())
}

pub fn of(command: &Command, cx: &App) -> Vec<String> {
    match cx
        .try_global::<Keymap>()
        .and_then(|keymap| keymap.changed.get(command.id))
    {
        Some(keys) => keys.clone(),
        None => command
            .defaults
            .iter()
            .map(|keys| keys.to_string())
            .collect(),
    }
}

pub fn is_changed(command: &Command, cx: &App) -> bool {
    cx.try_global::<Keymap>()
        .is_some_and(|keymap| keymap.changed.contains_key(command.id))
}

/// The other commands that have any of `keys`.
pub fn sharing(command: &Command, keys: &[String], cx: &App) -> Vec<&'static str> {
    let wanted: Vec<_> = keys.iter().filter_map(|keys| parse(keys)).collect();
    COMMANDS
        .iter()
        .filter(|other| other.id != command.id)
        .filter(|other| {
            of(other, cx)
                .iter()
                .filter_map(|keys| parse(keys))
                .any(|keys| wanted.contains(&keys))
        })
        .map(|other| other.name)
        .collect()
}

/// Gives `command` other keys, or with `None` its default ones.
pub fn set(command: &Command, keys: Option<Vec<String>>, cx: &mut App) -> Result<(), String> {
    let keymap = cx.default_global::<Keymap>();
    match keys {
        Some(keys) => keymap.changed.insert(command.id.into(), keys),
        None => keymap.changed.remove(command.id),
    };
    save_and_apply(cx)
}

pub fn reset_all(cx: &mut App) -> Result<(), String> {
    cx.default_global::<Keymap>().changed.clear();
    save_and_apply(cx)
}

pub(crate) fn save_and_apply(cx: &mut App) -> Result<(), String> {
    apply(cx);
    let keymap = cx.default_global::<Keymap>();
    let Some(store) = &keymap.store else {
        return Ok(());
    };
    let text = toml::to_string(&keymap.changed).map_err(|error| error.to_string())?;
    std::fs::write(store, text).map_err(|error| error.to_string())
}

/// Reads the changes kept in `store`, and keeps later ones there.
pub fn remember_in(store: PathBuf, cx: &mut App) {
    let read = match std::fs::read_to_string(&store) {
        Ok(text) => toml::from_str(&text).map_err(|error| error.to_string()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Default::default()),
        Err(error) => Err(error.to_string()),
    };
    match read {
        Ok(changed) => cx.set_global(Keymap {
            changed,
            store: Some(store),
        }),
        // Left alone, so that it can be mended.
        Err(error) => journal::error(format!("could not read {}: {error}", store.display()), cx),
    }
    apply(cx);
}

/// Binds every key anew.
pub fn apply(cx: &mut App) {
    cx.clear_key_bindings();
    // In Zed's menus.
    cx.bind_keys([
        KeyBinding::new("up", menu::SelectPrevious, Some("menu")),
        KeyBinding::new("down", menu::SelectNext, Some("menu")),
        KeyBinding::new("enter", menu::Confirm, Some("menu")),
        KeyBinding::new("escape", menu::Cancel, Some("menu")),
    ]);
    // The numbers of the recent files on the welcome page.
    cx.bind_keys([
        KeyBinding::new("cmd-1", OpenRecent1, None),
        KeyBinding::new("cmd-2", OpenRecent2, None),
        KeyBinding::new("cmd-3", OpenRecent3, None),
        KeyBinding::new("cmd-4", OpenRecent4, None),
        KeyBinding::new("cmd-5", OpenRecent5, None),
    ]);
    for command in COMMANDS {
        for keys in of(command, cx) {
            let action = (command.action)();
            match KeyBinding::load(&keys, action, None, false, None, cx) {
                Ok(binding) if parse(&keys).is_some() => cx.bind_keys([binding]),
                _ => journal::error_once(format!("{}: no such keys: {keys}", command.name), cx),
            }
        }
    }
    // Anew, to show the new keys.
    menus::set(cx);
}
