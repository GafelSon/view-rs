//! What is known of the model, above the status bar.

use std::path::Path;

use gpui::{AnyElement, FontWeight};
use ui::prelude::*;

use super::{small, theme::NAV};
use crate::utils::file;

/// What is known of the model, above the status bar.
pub(crate) fn panel(
    width: Pixels,
    file: Option<&Path>,
    bytes: Option<u64>,
    status_bar: AnyElement,
    empty: Option<AnyElement>,
    cx: &App,
) -> impl IntoElement {
    let colors = cx.theme().colors();
    let row = |name, value: String| {
        h_flex()
            .justify_between()
            .gap_2()
            .child(small(name).color(Color::Muted))
            .child(Label::new(value).size(LabelSize::Small).truncate())
    };
    let details = v_flex()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .px_3()
        // Its heading stays level with the bar of the canvas box.
        .gap_2()
        .child(
            h_flex()
                .h(NAV)
                .flex_none()
                .child(small("Model details").weight(FontWeight::SEMIBOLD)),
        );
    let details = match file {
        Some(path) => {
            let format = path.extension().unwrap_or_default().to_string_lossy();
            details
                .child(row("Name", file::name(path)))
                .child(row("Format", format.to_uppercase()))
                .child(row("Size", bytes.map_or("…".into(), file::size)))
        }
        None => details,
    };
    // Without a model there is nothing to head.
    let details = match empty {
        Some(empty) => div().flex_1().min_h_0().child(empty).into_any_element(),
        None => details.into_any_element(),
    };
    v_flex()
        .debug_selector(|| "side-panel".into())
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .w(width)
        .bg(colors.panel_background)
        .child(details)
        .child(status_bar)
}
