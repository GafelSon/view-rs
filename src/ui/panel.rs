//! The right panel: the cards, above the status bar.

use gpui::AnyElement;
use ui::prelude::*;

use super::theme::GAP;

pub(crate) fn panel(
    width: Pixels,
    cards: Vec<AnyElement>,
    status_bar: AnyElement,
    empty: Option<AnyElement>,
    cx: &App,
) -> impl IntoElement {
    let colors = cx.theme().colors();
    let cards = v_flex()
        .id("cards")
        .min_h_0()
        .overflow_y_scroll()
        .pr(GAP)
        .pb(GAP)
        .gap(GAP)
        .children(cards);
    // Without a model the ways to open one take the room the cards leave.
    let content = match empty {
        Some(empty) => v_flex()
            .flex_1()
            .min_h_0()
            .child(div().flex_1().min_h_0().child(empty))
            .child(cards.flex_none()),
        None => v_flex().flex_1().min_h_0().child(cards.flex_1()),
    };
    v_flex()
        .debug_selector(|| "side-panel".into())
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .w(width)
        .bg(colors.panel_background)
        .child(content)
        .child(status_bar)
}
