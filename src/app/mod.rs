//! The state of the app, and what the user can do. `ui` shows it.

mod drawing;

mod input;
mod open;
mod pick;

use std::path::PathBuf;

use gpui::{Context, FocusHandle, Pixels, Point, Task, Window};

use crate::{
    models::{Camera, Model},
    utils::usage,
};
use drawing::Drawing;

pub struct Viewer {
    pub(crate) model: Option<Model>,
    pub(crate) name: String,
    /// Why the last file could not be opened.
    pub(crate) error: Option<String>,
    /// Replacing a task cancels it, so the latest file wins.
    pub(crate) loading: Option<Task<()>>,
    pub(crate) dialog: Option<Task<()>>,
    pub(crate) camera: Camera,
    /// Where the pointer was during a drag.
    pub(crate) drag_from: Option<Point<Pixels>>,
    pub(crate) focus: FocusHandle,
    pub(crate) drawing: Drawing,
    /// Processor and memory use, once a first second has passed.
    pub(crate) usage: Option<String>,
    _monitor: Task<()>,
}

impl Viewer {
    /// Shows the file at `path`, or a cube without one.
    pub fn new(path: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut viewer = Self {
            model: None,
            name: String::new(),
            error: None,
            loading: None,
            dialog: None,
            camera: Camera::default(),
            drag_from: None,
            focus: cx.focus_handle(),
            drawing: Drawing::default(),
            usage: None,
            _monitor: usage::watch(cx, Self::show_usage),
        };
        viewer.focus.focus(window, cx);
        match path {
            Some(path) => viewer.open(path, cx),
            None => {
                viewer.model = Some(Model::cube());
                viewer.name = "Cube".into();
            }
        }
        viewer
    }

    fn show_usage(&mut self, usage: String, cx: &mut Context<Self>) {
        // Redrawing the window costs more than measuring it.
        if self.usage.as_ref() != Some(&usage) {
            self.usage = Some(usage);
            cx.notify();
        }
    }
}
