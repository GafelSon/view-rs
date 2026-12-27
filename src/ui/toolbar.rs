//! The Open button and the name of the file.

use gpui::{Context, div, prelude::*, rgb};

use super::theme::{BUTTON, BUTTON_HOVER};
use crate::app::Viewer;

impl Viewer {
    pub(crate) fn toolbar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let title = match &self.loading {
            Some(_) => "Loading…".to_string(),
            None => self.name.clone(),
        };
        let open = div()
            .id("open")
            .px_3()
            .py_1()
            .rounded_md()
            .bg(rgb(BUTTON))
            .hover(|style| style.bg(rgb(BUTTON_HOVER)))
            .cursor_pointer()
            .child("Open")
            .on_click(cx.listener(|viewer, _, _, cx| viewer.choose_file(cx)));
        div()
            .flex()
            .items_center()
            .gap_3()
            .p_2()
            .child(open)
            .child(title)
    }
}
