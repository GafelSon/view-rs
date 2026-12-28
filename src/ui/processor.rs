//! The processor's card.

use gpui::{AnyElement, relative};
use ui::{Chip, prelude::*};

use crate::{app::Viewer, utils::file};

/// A boxed figure.
fn tile(name: &'static str, value: String, under: Option<AnyElement>, cx: &App) -> Div {
    let colors = cx.theme().colors();
    v_flex()
        .flex_1()
        .min_w_0()
        .p_2()
        .gap_1()
        .rounded_md()
        .bg(colors.element_background)
        .child(Label::new(name).size(LabelSize::XSmall).color(Color::Muted))
        .child(Label::new(value).size(LabelSize::Large).truncate())
        .children(under)
}

/// How full something is, from 0 to 1.
fn bar(share: f32, cx: &App) -> AnyElement {
    let colors = cx.theme().colors();
    div()
        .h_1()
        .w_full()
        .rounded_full()
        .bg(colors.border_variant)
        .child(
            div()
                .h_full()
                .w(relative(share.clamp(0.0, 1.0)))
                .rounded_full()
                .bg(colors.text_accent),
        )
        .into_any_element()
}

/// The last values, the tallest of them filling the height.
fn history(values: impl Iterator<Item = f32> + Clone, cx: &App) -> AnyElement {
    let most = values.clone().fold(f32::MIN_POSITIVE, f32::max);
    let color = cx.theme().colors().text_accent;
    h_flex()
        .h_6()
        .items_end()
        .gap_px()
        .children(values.map(|value| div().flex_1().h(relative(value / most)).bg(color)))
        .into_any_element()
}

impl Viewer {
    /// `None` unless its extension is installed.
    pub(crate) fn processor(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let usage = self.usage.as_ref()?;
        let unknown = || "…".to_string();
        let millis = |seconds: f32| seconds * 1000.0;
        let drawn = self.drawing.last;
        let times = self.drawing.times.iter().copied();

        let heading = h_flex()
            .gap_2()
            .justify_between()
            .child(
                v_flex()
                    .min_w_0()
                    .child(
                        Label::new(usage.chip.clone().unwrap_or_else(unknown))
                            .size(LabelSize::Small)
                            .truncate(),
                    )
                    .child(
                        Label::new(format!("{} cores", usage.cores))
                            .size(LabelSize::XSmall)
                            .color(Color::Muted),
                    ),
            )
            .child(Chip::new(self.drawing.renderer()));

        let cpu = tile(
            "CPU use",
            usage.cpu.map_or_else(unknown, |cpu| format!("{cpu:.1}%")),
            usage.cpu.map(|cpu| bar(cpu / 100.0, cx)),
            cx,
        );
        let share = usage.memory.zip(usage.total);
        let memory = tile(
            "Memory",
            usage.memory.map_or_else(unknown, file::size),
            share.map(|(used, total)| bar(used as f32 / total.max(1) as f32, cx)),
            cx,
        );
        let time = tile(
            "Draw time",
            drawn.map_or_else(unknown, |(took, _)| {
                format!("{:.1} ms", millis(took.as_secs_f32()))
            }),
            drawn.is_some().then(|| history(times, cx)),
            cx,
        );
        let picture = tile(
            "Picture",
            drawn.map_or_else(unknown, |(_, bytes)| file::size(bytes)),
            None,
            cx,
        );
        let body = v_flex()
            .debug_selector(|| "processor".into())
            .gap_2()
            .child(heading)
            .child(h_flex().gap_2().items_stretch().child(cpu).child(memory))
            .child(h_flex().gap_2().items_stretch().child(time).child(picture));
        Some(body.into_any_element())
    }
}
