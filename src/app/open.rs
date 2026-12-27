//! Opens a file.

use std::path::{Path, PathBuf};

use gpui::{Context, prelude::*};

use super::Viewer;
use crate::{
    models::{Camera, Model},
    services::loader::load,
};

impl Viewer {
    /// Loads off the UI thread. The current model stays until the new one is ready.
    pub(crate) fn open(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.error = None;
        self.loading = Some(cx.spawn(async move |viewer, cx| {
            let source = path.clone();
            let loaded = cx.background_spawn(async move { load(&source) }).await;
            // Fails only if the window is already gone.
            let _ = viewer.update(cx, |viewer, cx| viewer.loaded(&path, loaded, cx));
        }));
        cx.notify();
    }

    fn loaded(&mut self, path: &Path, loaded: Result<Model, String>, cx: &mut Context<Self>) {
        self.loading = None;
        match loaded {
            Ok(model) => {
                self.error = model.warning.clone();
                self.model = Some(model);
                self.drawing.expire();
                self.name = path
                    .file_name()
                    .unwrap_or(path.as_os_str())
                    .to_string_lossy()
                    .into_owned();
                self.camera = Camera::default();
            }
            Err(reason) => {
                self.error = Some(format!("Could not load {}: {reason}", path.display()));
            }
        }
        cx.notify();
    }
}
