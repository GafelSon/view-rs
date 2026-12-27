//! Ways to pick a file: the dialogs, the list of recent ones, and dropping.

use std::path::PathBuf;

use gpui::{ExternalPaths, PathPromptOptions, ScrollHandle, TaskExt as _};
use ui::prelude::*;

use super::{OpenFiles, ToggleFilePicker, Viewer};
use crate::{services::recent as files, utils::file};

#[derive(Default)]
pub(crate) struct Picker {
    pub(crate) query: String,
    pub(crate) marked: usize,
    /// Keeps the marked one in sight.
    pub(crate) scroll: ScrollHandle,
}

impl Viewer {
    pub(crate) fn drop_files(
        &mut self,
        files: &ExternalPaths,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.picker = None;
        self.open_files(files.paths().to_vec(), cx);
    }

    pub(crate) fn choose_files(
        &mut self,
        _: &OpenFiles,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.picker = None;
        cx.notify();
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Open".into()),
        });
        cx.spawn_in(window, async move |viewer, cx| {
            let answer = paths.await?;
            viewer.update(cx, |viewer, cx| match answer {
                Ok(Some(paths)) => viewer.open_files(paths, cx),
                Ok(None) => {}
                Err(error) => {
                    viewer.fail(format!("could not open: {error}"), cx);
                    cx.notify();
                }
            })
        })
        .detach_and_log_err(cx);
    }

    pub(crate) fn toggle_file_picker(
        &mut self,
        _: &ToggleFilePicker,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.picker.take().is_none() {
            if self.selector.is_some() {
                self.close_selector(None, window, cx);
            }
            self.picker = Some(Picker::default());
            self.focus.focus(window, cx);
        }
        cx.notify();
    }

    /// What the search leaves: the files of this window, then the recent ones
    /// that are not among them and are still there.
    pub(crate) fn listed(&self, cx: &App) -> (Vec<PathBuf>, Vec<PathBuf>) {
        let query = self
            .picker
            .as_ref()
            .map(|picker| picker.query.to_lowercase())
            .unwrap_or_default();
        let matches = |path: &&PathBuf| file::name(path).to_lowercase().contains(&query);
        let open: Vec<PathBuf> = self.held_paths();
        let open_here = open.iter().filter(matches).cloned().collect();
        let recent = cx
            .try_global::<files::Recent>()
            .map(|recent| {
                recent
                    .files
                    .iter()
                    .filter(|path| !open.contains(path) && path.is_file())
                    .filter(matches)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        (open_here, recent)
    }

    pub(crate) fn pick(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.picker = None;
        self.open_files(vec![path], cx);
    }

    pub(crate) fn choose_dev_extension(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Install".into()),
        });
        cx.spawn_in(window, async move |viewer, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            let Some(path) = paths.first() else {
                return;
            };
            viewer
                .update_in(cx, |viewer, window, cx| {
                    viewer.install(path, window, cx);
                })
                .ok();
        })
        .detach();
    }
}
