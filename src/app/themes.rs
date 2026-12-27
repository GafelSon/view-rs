//! Choosing a theme as in Zed: the window takes the colors of the one marked,
//! Enter keeps it and Escape goes back.

use gpui::{ScrollHandle, SharedString};
use theme::GlobalTheme;
use ui::prelude::*;

use super::{ToggleThemeSelector, Viewer};
use crate::{models::journal, services::colors};

pub(crate) struct Selector {
    pub(crate) query: String,
    pub(crate) marked: usize,
    /// The theme to go back to.
    pub(crate) before: SharedString,
    /// Keeps the marked one in sight.
    pub(crate) scroll: ScrollHandle,
}

impl Selector {
    pub(crate) fn shown(&self, cx: &App) -> Vec<SharedString> {
        let query = self.query.to_lowercase();
        colors::names(cx)
            .into_iter()
            .filter(|name| name.to_lowercase().contains(&query))
            .collect()
    }
}

impl Viewer {
    pub(crate) fn toggle_theme_selector(
        &mut self,
        _: &ToggleThemeSelector,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.selector.is_some() {
            self.close_selector(None, window, cx);
        } else {
            self.open_selector(window, cx);
        }
    }

    pub(crate) fn open_selector(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.picker = None;
        let before = GlobalTheme::theme(cx).name.clone();
        let marked = colors::names(cx)
            .iter()
            .position(|name| *name == before)
            .unwrap_or(0);
        let scroll = ScrollHandle::new();
        scroll.scroll_to_item(marked);
        self.selector = Some(Selector {
            scroll,
            query: String::new(),
            marked,
            before,
        });
        self.focus.focus(window, cx);
        cx.notify();
    }

    /// Keeps `chosen`, or without one goes back to the theme from before.
    pub(crate) fn close_selector(
        &mut self,
        chosen: Option<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(selector) = self.selector.take() else {
            return;
        };
        match chosen {
            Some(name) => match colors::choose(&name, window.appearance().into(), cx) {
                Ok(()) => journal::info(format!("Theme: {name}"), cx),
                Err(error) => self.fail(format!("could not keep the theme: {error}"), cx),
            },
            None => colors::preview(&selector.before, cx),
        }
        cx.notify();
    }
}
