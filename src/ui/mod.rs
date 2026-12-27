//! What the window looks like.

mod status_bar;
mod theme;
mod toolbar;
mod viewport;

use gpui::{Context, Window, div, prelude::*, rgb};

use crate::app::Viewer;

impl Render for Viewer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let error = self.error.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::background())
            .text_color(rgb(theme::TEXT))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .on_drop(cx.listener(Self::drop_files))
            .child(self.toolbar(cx))
            .children(error.map(|reason| div().px_2().text_color(rgb(theme::ERROR)).child(reason)))
            .child(self.viewport(cx))
            .child(self.status_bar())
    }
}
