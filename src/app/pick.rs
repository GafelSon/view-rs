//! Ways to pick a file: the dialog, and dropping it on the window.

use std::path::PathBuf;

use gpui::{Context, ExternalPaths, PathPromptOptions, Window};

use super::Viewer;

impl Viewer {
    pub(crate) fn choose_file(&mut self, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        self.dialog = Some(cx.spawn(async move |viewer, cx| {
            let chosen = match answer.await {
                Ok(Ok(Some(paths))) => Ok(paths.into_iter().next()),
                Ok(Err(error)) => Err(format!("Could not show the file dialog: {error}")),
                // Cancelled.
                Ok(Ok(None)) | Err(_) => Ok(None),
            };
            // Fails only if the window is already gone.
            let _ = viewer.update(cx, |viewer, cx| match chosen {
                Ok(Some(path)) => viewer.open(path, cx),
                Ok(None) => {}
                Err(reason) => {
                    viewer.error = Some(reason);
                    cx.notify();
                }
            });
        }));
    }

    /// Opens the first glTF file dropped, or else the first file so its problem is shown.
    pub(crate) fn drop_files(
        &mut self,
        files: &ExternalPaths,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_model = |path: &&PathBuf| {
            path.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("glb") || e.eq_ignore_ascii_case("gltf"))
        };
        let paths = files.paths();
        if let Some(path) = paths.iter().find(is_model).or(paths.first()) {
            self.open(path.clone(), cx);
        }
    }
}
