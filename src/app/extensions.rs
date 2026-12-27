//! Installing and uninstalling extensions.

use std::path::Path;

use ui::prelude::*;

use super::Viewer;
use crate::{
    models::{extension::Extension, journal},
    services::{
        colors,
        extensions::{self, Folders},
    },
};

/// The tabs of the page, as Zed has them.
#[derive(Clone, Copy, PartialEq, Default)]
pub(crate) enum Filter {
    #[default]
    All,
    Installed,
    NotInstalled,
}

impl Filter {
    pub(crate) fn shows(self, extension: &Extension) -> bool {
        match self {
            Filter::All => true,
            Filter::Installed => extension.installed,
            Filter::NotInstalled => !extension.installed,
        }
    }
}

impl Viewer {
    pub(crate) fn reload_extensions(&mut self, cx: &mut Context<Self>) {
        self.extensions = cx.global::<Folders>().list();
        // A broken one is logged once, not each time the page is opened.
        for reason in self
            .extensions
            .iter()
            .filter_map(|found| found.as_ref().err())
        {
            journal::error_once(reason.clone(), cx);
        }
        cx.notify();
    }

    /// As in Zed, installing themes offers them at once.
    pub(crate) fn install(&mut self, from: &Path, window: &mut Window, cx: &mut Context<Self>) {
        let done = extensions::install(from, &cx.global::<Folders>().installed);
        match done {
            Ok(extension) => {
                let problems = colors::add(&extension, cx);
                self.problem = None;
                journal::info(format!("Installed {}", extension.name), cx);
                if !problems.is_empty() {
                    self.fail(problems.join("\n"), cx);
                }
                if !extension.themes.is_empty() {
                    self.open_selector(window, cx);
                }
            }
            Err(reason) => self.fail(reason, cx),
        }
        self.reload_extensions(cx);
    }

    pub(crate) fn uninstall(
        &mut self,
        extension: &Extension,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // While its files can still be read.
        colors::remove(extension, cx);
        self.problem = None;
        match extensions::uninstall(&extension.folder) {
            Ok(()) => journal::info(format!("Uninstalled {}", extension.name), cx),
            Err(reason) => self.fail(reason, cx),
        }
        self.reload_extensions(cx);
        // Another extension may have a theme of the same name.
        for other in self.extensions.iter().flatten().filter(|e| e.installed) {
            colors::add(other, cx);
        }
        if let Err(error) = colors::apply(window.appearance().into(), cx) {
            self.fail(format!("could not change the theme: {error}"), cx);
        }
    }
}
