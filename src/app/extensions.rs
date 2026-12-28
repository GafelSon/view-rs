//! Installing and uninstalling extensions.

use std::path::Path;

use ui::prelude::*;

use super::{Traced, Usage, Viewer};
use crate::{
    models::{Light, extension::Extension, journal},
    services::{
        colors,
        extensions::{self, Folders},
        renderer,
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
        self.apply_features(cx);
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

    /// Switches on what the installed extensions bring, and off the rest.
    pub(crate) fn apply_features(&mut self, cx: &mut Context<Self>) {
        self.drawing.set_grid(cx.global::<Folders>().has("grid"));
        self.navigator = cx.global::<Folders>().has("navigator");
        self.inspector = cx.global::<Folders>().has("inspector");
        self.raytracing = cx.global::<Folders>().has("raytracing");
        if !self.raytracing && !matches!(self.drawing.traced(), Traced::Not) {
            self.drawing.live();
        }
        self.blueprint = cx.global::<Folders>().has("blueprint");
        self.lights = cx.global::<Folders>().has("lights");
        if !self.lights {
            self.camera.light = Light::default();
        }
        self.textures = cx.global::<Folders>().has("textures");
        if !self.textures {
            self.camera.plain = false; // or nothing could show them again
        }
        let wanted = cx.global::<Folders>().has("opengl");
        if wanted != (self.drawing.renderer() != "CPU") {
            match wanted.then(renderer::gpu).transpose() {
                Ok(gpu) => self.drawing.set_gpu(gpu),
                Err(reason) => journal::error_once(format!("{reason}. The CPU draws instead."), cx),
            }
        }
        if !cx.global::<Folders>().has("processor") {
            self.usage = None;
        } else if self.usage.is_none() {
            self.usage = Some(Usage::watch(cx));
        }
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
