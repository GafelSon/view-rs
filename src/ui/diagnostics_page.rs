//! The page of errors and log.

use ui::{Headline, HeadlineSize, prelude::*};

use crate::{app::Viewer, models::journal::Journal};

impl Viewer {
    pub(crate) fn diagnostics_page(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let border = cx.theme().colors().border_variant;
        // Newest first.
        let rows: Vec<_> = cx
            .try_global::<Journal>()
            .into_iter()
            .flat_map(|journal| journal.entries.iter().rev())
            .map(|entry| {
                let (icon, color, kind) = if entry.error {
                    (IconName::XCircle, Color::Error, "error")
                } else {
                    (IconName::Info, Color::Muted, "log")
                };
                h_flex()
                    .debug_selector(move || format!("entry-{kind}"))
                    .flex_none()
                    .items_start()
                    .gap_2()
                    .px_4()
                    .py_1()
                    .child(Icon::new(icon).size(IconSize::Small).color(color))
                    .child(
                        Label::new(entry.at.clone())
                            .size(LabelSize::Small)
                            .color(Color::Muted),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(Label::new(entry.text.clone()).size(LabelSize::Small)),
                    )
            })
            .collect();
        let empty = rows.is_empty().then(|| {
            div()
                .px_4()
                .child(Label::new("No problems, and nothing in the log.").color(Color::Muted))
        });
        let clear = Button::new("clear-log", "Clear")
            .style(ButtonStyle::Outlined)
            .size(ButtonSize::Medium)
            .on_click(cx.listener(|viewer, _, _, cx| {
                cx.default_global::<Journal>().entries.clear();
                viewer.problem = None;
                cx.notify();
            }));
        v_flex()
            .debug_selector(|| "diagnostics-page".into())
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .child(
                h_flex()
                    .flex_wrap()
                    .justify_between()
                    .gap_2()
                    .p_4()
                    .border_b_1()
                    .border_color(border)
                    .child(Headline::new("Diagnostics").size(HeadlineSize::Large))
                    .child(div().debug_selector(|| "clear-log".into()).child(clear)),
            )
            .child(
                v_flex()
                    .id("log")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .py_2()
                    .children(rows)
                    .children(empty),
            )
    }
}
