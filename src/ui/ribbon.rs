//! The buttons that choose what the canvas shows.

use ui::{Tooltip, prelude::*};

use super::theme::{NAV, RIBBON};
use crate::app::{View, Viewer};

impl Viewer {
    pub(crate) fn ribbon(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let item = |view, id, icon, name, selector: &'static str| {
            let button = IconButton::new(id, icon)
                .icon_size(IconSize::Custom(rems_from_px(17_f32)))
                .size(ButtonSize::Medium)
                .width(NAV)
                // The accent alone marks the open one.
                .icon_color(if self.view == view {
                    Color::Accent
                } else {
                    Color::Muted
                })
                .aria_label(name)
                .tooltip(Tooltip::text(name))
                .on_click(cx.listener(move |viewer, _, _, cx| viewer.show(view, cx)));
            h_flex()
                .w_full()
                .h(NAV)
                .flex_none()
                .justify_center()
                .child(div().debug_selector(|| selector.into()).child(button))
        };
        let models = item(
            View::Models,
            "models",
            IconName::Box,
            "Models",
            "ribbon-models",
        );
        let extensions = item(
            View::Extensions,
            "extensions",
            IconName::Blocks,
            "Extensions",
            "ribbon-extensions",
        );
        v_flex()
            .w(RIBBON)
            .flex_none()
            // Level with the island beside it.
            .pt(px(1.))
            .gap_1()
            .bg(cx.theme().colors().panel_background)
            .child(models)
            .child(extensions)
    }
}
