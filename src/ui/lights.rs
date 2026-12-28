//! The lights' card: a knob of two buttons for each of its settings.

use gpui::{AnyElement, relative};
use ui::prelude::*;

use super::small;
use crate::{app::Viewer, models::Light};

struct Knob {
    id: &'static str,
    name: &'static str,
    unit: &'static str,
    range: [i16; 2],
    step: i16,
    value: fn(&mut Light) -> &mut i16,
}

#[rustfmt::skip]
const KNOBS: [Knob; 4] = [
    Knob { id: "strength", name: "Strength", unit: "%", range: [0, 150], step: 10, value: |l| &mut l.strength },
    Knob { id: "ambient", name: "Ambient", unit: "%", range: [0, 100], step: 5, value: |l| &mut l.ambient },
    Knob { id: "turn", name: "Turn", unit: "°", range: [-180, 180], step: 30, value: |l| &mut l.turn },
    Knob { id: "lift", name: "Height", unit: "°", range: [-90, 90], step: 15, value: |l| &mut l.lift },
];

fn knob(knob: &'static Knob, mut light: Light, cx: &mut Context<Viewer>) -> AnyElement {
    let value = *(knob.value)(&mut light);
    let [low, high] = knob.range;
    let share = f32::from(value - low) / f32::from(high - low);
    let button = |way: &'static str, icon, by: i16, cx: &mut Context<Viewer>| {
        let id = format!("{}-{way}", knob.id);
        let button = IconButton::new(SharedString::from(id.clone()), icon)
            .icon_size(IconSize::Small)
            .aria_label(id.clone())
            .on_click(cx.listener(move |viewer, _, _, cx| {
                let value = (knob.value)(&mut viewer.camera.light);
                *value = (*value + by).clamp(low, high);
                cx.notify();
            }));
        div().debug_selector(move || id).child(button)
    };
    let less = button("less", IconName::Dash, -knob.step, cx);
    let more = button("more", IconName::Plus, knob.step, cx);
    let colors = cx.theme().colors();
    let level = div()
        .h_1()
        .w_full()
        .rounded_full()
        .bg(colors.border_variant)
        .child(
            div()
                .h_full()
                .w(relative(share))
                .rounded_full()
                .bg(colors.text_accent),
        );
    v_flex()
        .gap_1()
        .child(
            h_flex()
                .justify_between()
                .child(small(knob.name).color(Color::Muted))
                .child(Label::new(format!("{value}{}", knob.unit)).size(LabelSize::Small)),
        )
        .child(
            h_flex()
                .gap_2()
                .child(less)
                .child(div().flex_1().child(level))
                .child(more),
        )
        .into_any_element()
}

impl Viewer {
    /// `None` unless its extension is installed and a model is loaded.
    pub(crate) fn lights_card(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.lights {
            return None;
        }
        self.current_model()?;
        let light = self.camera.light;
        let knobs: Vec<_> = KNOBS.iter().map(|k| knob(k, light, cx)).collect();
        let reset = Button::new("reset-light", "Reset light")
            .style(ButtonStyle::Outlined)
            .full_width()
            .on_click(cx.listener(|viewer, _, _, cx| {
                viewer.camera.light = Light::default();
                cx.notify();
            }));
        let card = v_flex()
            .debug_selector(|| "lights".into())
            .gap_2()
            .children(knobs)
            .child(div().debug_selector(|| "reset-light".into()).child(reset));
        Some(card.into_any_element())
    }
}
