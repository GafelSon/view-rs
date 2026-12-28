//! The state of the app, and what the user can do. `ui` shows it.

mod actions;
mod blueprint;
mod drawing;
mod extensions;
mod input;
mod keymap;
pub mod keys;
mod menus;
mod open;
mod pick;
mod textures;
mod themes;
mod usage;

use std::path::PathBuf;

use gpui::{FocusHandle, Font};
use theme::LoadThemes;
use ui::prelude::*;

pub use actions::*;
pub(crate) use blueprint::{Drawings, VIEWS};
#[cfg(test)]
pub(crate) use drawing::stretched;
pub(crate) use drawing::{Drawing, Traced};
pub(crate) use extensions::Filter;
pub(crate) use keymap::Editing;
pub(crate) use open::Held;
#[cfg(test)]
pub(crate) use open::KEEP;
pub(crate) use pick::Picker;
pub(crate) use textures::Thumbnails;
pub(crate) use themes::Selector;
pub(crate) use usage::Usage;

use crate::{
    models::{
        Camera,
        extension::{Category, Extension},
    },
    services::{colors, extensions::Folders},
};

pub(crate) const PANEL: Pixels = px(320.);

/// What the ribbon chooses.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum View {
    Models,
    Extensions,
    Diagnostics,
    Keymap,
}

/// What a drag over the canvas does.
#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) enum Tool {
    #[default]
    Orbit,
    Zoom,
    Pan,
}

/// What is dragged by the right edge of the canvas.
pub(crate) struct ResizeCanvas;

pub struct Viewer {
    pub(crate) font: Font,
    pub(crate) focus: FocusHandle,
    /// The canvas takes the room of the ribbon and the right panel.
    pub(crate) full_screen: bool,
    /// Whether the right panel is shown, outside full screen.
    pub(crate) right_open: bool,
    /// The width the canvas leaves free on the right. Below `PANEL` it covers
    /// the panel, which stays as it is; above, the panel widens.
    pub(crate) right_room: Pixels,
    pub(crate) view: View,
    /// Read each time their view is opened.
    pub(crate) extensions: Vec<Result<Extension, String>>,
    pub(crate) filter: Filter,
    /// Shows only the extensions of this category.
    pub(crate) category: Option<Category>,
    /// What is searched for among them.
    pub(crate) query: String,
    /// The models kept loaded.
    pub(crate) held: Vec<Held>,
    /// The one on the canvas.
    pub(crate) current: Option<PathBuf>,
    /// The picture of the model on the canvas.
    pub(crate) drawing: Drawing,
    /// Where the model is seen from.
    pub(crate) camera: Camera,
    /// Where a left-button drag on the canvas started.
    pub(crate) drag_from: Option<gpui::Point<Pixels>>,
    pub(crate) tool: Tool,
    /// Whether the controls are shown on the canvas.
    pub(crate) navigator: bool,
    /// Whether the panel tells what the model is made of.
    pub(crate) inspector: bool,
    /// Whether the panel shows the textures, and their small copies.
    pub(crate) textures: bool,
    /// Whether the panel has the light's settings.
    pub(crate) lights: bool,
    /// Whether the panel offers ray tracing.
    pub(crate) raytracing: bool,
    /// Whether the panel shows the technical drawings, and those made.
    pub(crate) blueprint: bool,
    pub(crate) drawings: Option<Drawings>,
    /// The one of `VIEWS` the card shows.
    pub(crate) blueprint_view: usize,
    /// Whether the drawing has the whole window.
    pub(crate) blueprint_full: bool,
    pub(crate) thumbnails: Option<Thumbnails>,
    /// Open while a file is being chosen.
    pub(crate) picker: Option<Picker>,
    /// What is searched for among the commands.
    pub(crate) key_query: String,
    /// Open while keys are being recorded.
    pub(crate) editing: Option<Editing>,
    /// Why the last thing asked for failed.
    pub(crate) problem: Option<String>,
    /// Open while a theme is being chosen.
    pub(crate) selector: Option<Selector>,
    /// What the app costs, watched only while asked for.
    pub(crate) usage: Option<Usage>,
}

/// Settings, colors and keys.
pub fn init(folders: Folders, cx: &mut App) -> anyhow::Result<()> {
    folders.prepare().map_err(anyhow::Error::msg)?;
    cx.set_global(folders);
    settings::init(cx);
    theme_settings::init(LoadThemes::JustBase, cx);
    colors::init(cx)?;

    cx.on_action(|_: &Quit, cx| cx.quit());
    keys::apply(cx);
    Ok(())
}

impl Viewer {
    pub fn new(font: Font, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(window, cx); // or the shortcut does not arrive
        let mut viewer = Self {
            font,
            focus,
            full_screen: false,
            right_open: true,
            right_room: PANEL,
            view: View::Models,
            extensions: Vec::new(),
            filter: Default::default(),
            category: None,
            query: String::new(),
            problem: None,
            selector: None,
            held: Vec::new(),
            current: None,
            drawing: Default::default(),
            camera: Camera::default(),
            drag_from: None,
            tool: Tool::Orbit,
            navigator: false,
            inspector: false,
            textures: false,
            lights: false,
            raytracing: false,
            blueprint: false,
            drawings: None,
            blueprint_view: 0,
            blueprint_full: false,
            thumbnails: None,
            picker: None,
            key_query: String::new(),
            editing: None,
            usage: None,
        };
        viewer.apply_features(cx);
        viewer
    }

    pub(crate) fn show(&mut self, view: View, cx: &mut Context<Self>) {
        self.view = view;
        self.blueprint_full = false;
        if view == View::Extensions {
            self.problem = None;
            self.reload_extensions(cx);
        }
        cx.notify();
    }

    pub(crate) fn open_extensions(
        &mut self,
        _: &OpenExtensions,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show(View::Extensions, cx);
    }

    pub(crate) fn toggle_full_screen(
        &mut self,
        _: &ToggleFullScreen,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The same keys bring the drawing back from the whole window.
        if self.blueprint_full {
            self.blueprint_full = false;
        } else {
            self.full_screen = !self.full_screen;
        }
        cx.notify();
    }

    /// From full screen it comes out of it, with the panel.
    pub(crate) fn toggle_right_dock(
        &mut self,
        _: &ToggleRightDock,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.right_open = self.full_screen || !self.right_open;
        self.full_screen = false;
        self.blueprint_full = false;
        cx.notify();
    }

    /// Keeps `reason` in the log, and says it where the user is.
    pub(crate) fn fail(&mut self, reason: impl Into<String>, cx: &mut Context<Self>) {
        let reason = reason.into();
        crate::models::journal::error(reason.clone(), cx);
        self.problem = Some(reason);
        cx.notify();
    }

    pub(crate) fn open_diagnostics(
        &mut self,
        _: &OpenDiagnostics,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.show(View::Diagnostics, cx);
    }

    pub(crate) fn open_keymap(&mut self, _: &OpenKeymap, _: &mut Window, cx: &mut Context<Self>) {
        self.show(View::Keymap, cx);
    }
}
