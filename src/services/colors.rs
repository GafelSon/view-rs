//! Which theme is used. Themes come from extensions; there is one choice for
//! when the system is light and one for when it is dark, as in Zed.

use std::{fs, path::PathBuf};

use gpui::{Global, SharedString};
use serde::{Deserialize, Serialize};
use theme::{Appearance, GlobalTheme, ThemeRegistry};
use theme_settings::{deserialize_user_theme, refine_theme_family};
use ui::prelude::*;

use super::extensions::{self, Folders};
use crate::models::{extension::Extension, journal};

pub(crate) const DARK: &str = "Gafelson Pro Dark Island";

pub(crate) const LIGHT: &str = "Gafelson Pro Light Island";

#[derive(Serialize, Deserialize)]
pub(crate) struct Choice {
    pub(crate) light: String,
    pub(crate) dark: String,
    /// Where the choice is kept. `None` in tests.
    #[serde(skip)]
    pub(crate) file: Option<PathBuf>,
}

impl Global for Choice {}

/// To be called once, after `theme_settings::init`.
pub fn init(cx: &mut App) -> anyhow::Result<()> {
    let installed = cx.global::<Folders>().installed.clone();
    for extension in extensions::read(&installed).iter().flatten() {
        for problem in add(extension, cx) {
            journal::error(problem, cx);
        }
    }
    cx.set_global(Choice {
        light: LIGHT.into(),
        dark: DARK.into(),
        file: None,
    });
    apply(cx.window_appearance().into(), cx)
}

/// Reads the choice kept in `file`, and keeps later ones there.
pub fn remember_in(file: PathBuf, cx: &mut App) -> anyhow::Result<()> {
    if let Ok(text) = fs::read_to_string(&file) {
        match toml::from_str::<Choice>(&text) {
            Ok(choice) => cx.set_global(choice),
            Err(error) => journal::error(format!("could not read {}: {error}", file.display()), cx),
        }
    }
    cx.global_mut::<Choice>().file = Some(file);
    apply(cx.window_appearance().into(), cx)
}

/// Loads the themes of an extension. A file that cannot be read gives a reason.
pub fn add(extension: &Extension, cx: &mut App) -> Vec<String> {
    let registry = ThemeRegistry::global(cx);
    let mut problems = Vec::new();
    for file in &extension.themes {
        match read_family(file) {
            Ok(family) => registry.insert_theme_families([refine_theme_family(family)]),
            Err(reason) => problems.push(format!("{}: {reason}", file.display())),
        }
    }
    for problem in &problems {
        eprintln!("{problem}");
    }
    problems
}

/// Unloads them again.
pub fn remove(extension: &Extension, cx: &mut App) {
    let names: Vec<SharedString> = extension
        .themes
        .iter()
        .filter_map(|file| read_family(file).ok())
        .flat_map(|family| family.themes)
        .map(|theme| theme.name.into())
        .collect();
    ThemeRegistry::global(cx).remove_user_themes(&names);
}

pub(crate) fn read_family(
    file: &std::path::Path,
) -> anyhow::Result<theme_settings::ThemeFamilyContent> {
    deserialize_user_theme(&fs::read(file)?)
}

/// All themes that can be chosen.
pub fn names(cx: &App) -> Vec<SharedString> {
    ThemeRegistry::global(cx).list_names()
}

/// Shows a theme without choosing it.
pub fn preview(name: &str, cx: &mut App) {
    match ThemeRegistry::global(cx).get(name) {
        Ok(theme) => GlobalTheme::update_theme(cx, theme),
        Err(error) => eprintln!("could not show the theme: {error}"),
    }
    cx.refresh_windows();
}

/// Uses `name` from now on, while the system looks as it does.
pub fn choose(name: &str, appearance: Appearance, cx: &mut App) -> anyhow::Result<()> {
    let choice = cx.global_mut::<Choice>();
    if appearance.is_light() {
        choice.light = name.into();
    } else {
        choice.dark = name.into();
    }
    if let Some(file) = &choice.file {
        fs::write(file, toml::to_string(choice)?)?;
    }
    preview(name, cx);
    Ok(())
}

/// Changes the colors when the system changes between light and dark.
pub fn follow_system(window: &mut Window) {
    window
        .observe_window_appearance(|window, cx| {
            if let Err(error) = apply(window.appearance().into(), cx) {
                eprintln!("could not change the theme: {error:#}");
            }
            window.refresh();
        })
        .detach();
}

/// The chosen theme, or the Gafelson one. With both uninstalled, the colors stay.
pub fn apply(appearance: Appearance, cx: &mut App) -> anyhow::Result<()> {
    let choice = cx.global::<Choice>();
    let (name, usual) = if appearance.is_light() {
        (&choice.light, LIGHT)
    } else {
        (&choice.dark, DARK)
    };
    let registry = ThemeRegistry::global(cx);
    if let Ok(theme) = registry.get(name).or_else(|_| registry.get(usual)) {
        GlobalTheme::update_theme(cx, theme);
    }
    cx.refresh_windows();
    Ok(())
}
