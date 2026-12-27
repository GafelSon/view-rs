//! The model.

use gpui::{Context, MouseButton, canvas, div, prelude::*};

use crate::app::Viewer;

impl Viewer {
    /// Takes the room the rest leaves.
    pub(crate) fn viewport(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let viewer = cx.entity();
        let model = canvas(
            |_, _, _| {},
            move |bounds, _, window, cx| {
                viewer.update(cx, |viewer, _| {
                    if let Some(model) = &viewer.model {
                        viewer.drawing.paint(model, viewer.camera, bounds, window);
                    }
                })
            },
        );
        div()
            .flex_1()
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_scroll(cx.listener(Self::scroll))
            .child(model.size_full())
    }
}
