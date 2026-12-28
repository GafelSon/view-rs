//! Opens files, and keeps the loaded ones for a while.

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, SystemTime},
};

use gpui::Task;
use ui::prelude::*;

use super::{CloseFile, View, Viewer};
use crate::{
    models::{Camera, Model, journal},
    services::{
        loader::load,
        recent::{self as files, recent},
    },
    utils::file,
};

/// How long a model that was left stays loaded.
pub(crate) const KEEP: Duration = Duration::from_secs(120);

pub(crate) struct Held {
    pub(crate) path: PathBuf,
    /// Without one it is still loading.
    pub(crate) model: Option<Result<Arc<Model>, String>>,
    /// The size of the file.
    pub(crate) bytes: u64,
    /// When the file was last written, to load it again if that changes.
    pub(crate) written: Option<SystemTime>,
    pub(crate) _loading: Task<()>,
    /// Runs while the model is off the canvas. Dropping it keeps the model.
    pub(crate) closing: Option<Task<()>>,
}

pub(crate) fn written(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path)
        .and_then(|file| file.modified())
        .ok()
}

impl Viewer {
    /// Shows the first of `paths` that is a model, and lists them all.
    pub(crate) fn open_files(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.problem = None;
        let (models, others): (Vec<_>, Vec<_>) =
            paths.into_iter().partition(|path| file::is_model(path));
        if let Some(other) = others.first() {
            self.fail(format!("{} is not a glTF model", file::name(other)), cx);
        }
        // Backwards, so the first ends on top of the recent ones.
        for path in models.iter().rev() {
            if let Err(error) = files::remember(path, cx) {
                self.fail(format!("could not keep the recent files: {error}"), cx);
            }
        }
        // The first is shown; the others are loaded behind it for a while.
        for path in models.iter().rev() {
            self.hold(path, cx);
        }
        if let Some(first) = models.into_iter().next() {
            self.current = Some(first);
            self.camera = Camera::default();
            self.drag_from = None;
        }
        self.keep_current(cx);
        self.view = View::Models;
        cx.notify();
    }

    pub(crate) fn open_recent(&mut self, index: usize, cx: &mut Context<Self>) {
        // As in Zed, the numbers work on this page only.
        if self.view != View::Models || self.current.is_some() {
            return;
        }
        if let Some(path) = recent(cx).into_iter().nth(index) {
            self.open_files(vec![path], cx);
        }
    }

    /// Loads `path` unless it is loaded as it is now, and puts it first.
    pub(crate) fn hold(&mut self, path: &Path, cx: &mut Context<Self>) {
        let written = written(path);
        if let Some(index) = self.held.iter().position(|held| held.path == path) {
            let held = self.held.remove(index);
            if held.written == written && !matches!(held.model, Some(Err(_))) {
                self.held.insert(0, held);
                return;
            }
        }
        let file = path.to_path_buf();
        let read = cx.background_spawn(async move { load(&file).map(Arc::new) });
        let file = path.to_path_buf();
        let loading = cx.spawn(async move |viewer, cx| {
            let model = read.await;
            // Fails only if the window is already gone.
            _ = viewer.update(cx, |viewer, cx| {
                if let Some(held) = viewer.held.iter_mut().find(|held| held.path == file) {
                    let name = file::name(&file);
                    match &model {
                        Ok(model) => {
                            journal::info(format!("Loaded {name}"), cx);
                            if let Some(warning) = &model.warning {
                                journal::error(format!("{name}: {warning}"), cx);
                            }
                        }
                        Err(reason) => {
                            journal::error(format!("Could not load {name}: {reason}"), cx)
                        }
                    }
                    held.model = Some(model);
                    cx.notify();
                }
            });
        });
        self.held.insert(
            0,
            Held {
                path: path.into(),
                model: None,
                bytes: std::fs::metadata(path).map_or(0, |file| file.len()),
                written,
                _loading: loading,
                closing: None,
            },
        );
    }

    /// Starts and stops the clocks, after the one on the canvas has changed.
    pub(crate) fn keep_current(&mut self, cx: &mut Context<Self>) {
        for held in &mut self.held {
            if self.current.as_ref() == Some(&held.path) {
                held.closing = None;
            } else if held.closing.is_none() {
                let path = held.path.clone();
                held.closing = Some(cx.spawn(async move |viewer, cx| {
                    cx.background_executor().timer(KEEP).await;
                    _ = viewer.update(cx, |viewer, cx| {
                        viewer.held.retain(|held| held.path != path);
                        let name = file::name(&path);
                        journal::info(format!("Closed {name}, not shown lately"), cx);
                        cx.notify();
                    });
                }));
            }
        }
    }

    /// Closes a model at once. It stays among the recent files.
    pub(crate) fn close_held(&mut self, path: &Path, cx: &mut Context<Self>) {
        self.held.retain(|held| held.path != path);
        if self.current.as_deref() == Some(path) {
            // Back to the one shown before it.
            self.current = self.held.first().map(|held| held.path.clone());
            self.keep_current(cx);
        }
        cx.notify();
    }

    /// Leaves the page of the app that is open, else closes the model, and
    /// without one the window.
    pub(crate) fn close_file(
        &mut self,
        _: &CloseFile,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.view != View::Models {
            self.show(View::Models, cx);
        } else if let Some(path) = self.current.clone() {
            self.close_held(&path, cx);
        } else {
            window.remove_window();
        }
    }

    /// What the canvas says instead of showing its model.
    pub(crate) fn canvas_text(&self) -> Option<(String, Color)> {
        if let Some(problem) = &self.problem {
            return Some((problem.clone(), Color::Error));
        }
        let name = file::name(self.current.as_ref()?);
        match &self.current_held()?.model {
            None => Some((format!("Loading {name}…"), Color::Muted)),
            Some(Err(reason)) => Some((format!("Could not load {name}: {reason}"), Color::Error)),
            Some(Ok(_)) => None,
        }
    }

    pub(crate) fn current_held(&self) -> Option<&Held> {
        let path = self.current.as_ref()?;
        self.held.iter().find(|held| &held.path == path)
    }

    pub(crate) fn current_model(&self) -> Option<&Arc<Model>> {
        self.current_held()?.model.as_ref()?.as_ref().ok()
    }

    /// The loaded models, the last shown first.
    pub(crate) fn held_paths(&self) -> Vec<PathBuf> {
        self.held.iter().map(|held| held.path.clone()).collect()
    }
}
