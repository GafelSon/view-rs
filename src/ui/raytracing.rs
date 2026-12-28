//! The ray tracing card.

use gpui::AnyElement;
use ui::prelude::*;

use crate::app::{Traced, Viewer};

impl Viewer {
    /// `None` unless its extension is installed and a model is loaded.
    pub(crate) fn raytracing_card(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.raytracing {
            return None;
        }
        self.current_model()?;
        let (said, label, live) = match self.drawing.traced() {
            Traced::Not => ("A still picture with shadows.".to_string(), "Render", false),
            Traced::Running => ("Rendering…".to_string(), "Cancel", true),
            Traced::Done(took) => (
                format!("Rendered in {:.1} s. Move to go back.", took.as_secs_f32()),
                "Live view",
                true,
            ),
        };
        let button = Button::new("trace", label)
            .style(ButtonStyle::Outlined)
            .full_width()
            .on_click(cx.listener(move |viewer, _, window, cx| {
                if live {
                    viewer.drawing.live();
                    cx.notify();
                } else {
                    viewer.trace(window, cx);
                }
            }));
        let card = v_flex()
            .debug_selector(|| "raytracing".into())
            .gap_2()
            .child(Label::new(said).size(LabelSize::Small).color(Color::Muted))
            .child(div().debug_selector(|| "trace".into()).child(button));
        Some(card.into_any_element())
    }
}
