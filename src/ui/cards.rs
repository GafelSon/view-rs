//! The cards of the right panel. Each can be dragged by its heading to another
//! place, and minimized to the heading alone.
//!
//! To add one, write what it shows and list it in `CARDS`.

use gpui::{AnyElement, FontWeight};
use ui::prelude::*;

use super::small;
use crate::{
    app::Viewer,
    services::layout::{self, Layout},
    utils::file,
};

struct Card {
    /// Kept in the saved layout, so it must not change.
    id: &'static str,
    title: &'static str,
    /// `None` while there is nothing to show, which hides the card.
    body: fn(&Viewer, &mut Context<Viewer>) -> Option<AnyElement>,
}

const CARDS: &[Card] = &[
    Card {
        id: "model",
        title: "Model details",
        body: Viewer::model_details,
    },
    Card {
        id: "inspector",
        title: "Inspector",
        body: Viewer::inspector_card,
    },
    Card {
        id: "textures",
        title: "Textures",
        body: Viewer::textures_card,
    },
    Card {
        id: "lights",
        title: "Lights",
        body: Viewer::lights_card,
    },
    Card {
        id: "raytracing",
        title: "Ray Tracing",
        body: Viewer::raytracing_card,
    },
    Card {
        id: "blueprint",
        title: "Blueprint",
        body: Viewer::blueprint_card,
    },
    Card {
        id: "processor",
        title: "Processor",
        body: Viewer::processor,
    },
];

/// What is under the pointer while a card is dragged.
#[derive(Clone)]
struct Dragged {
    id: &'static str,
    title: &'static str,
}

impl Render for Dragged {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = cx.theme().colors();
        div()
            .px_3()
            .py_1()
            .rounded_md()
            .border_1()
            .border_color(colors.border)
            .bg(colors.elevated_surface_background)
            .child(small(self.title))
    }
}

/// A name and its value, on one line.
pub(crate) fn row(name: &'static str, value: String) -> impl IntoElement {
    h_flex()
        .justify_between()
        .gap_2()
        .child(small(name).color(Color::Muted))
        .child(Label::new(value).size(LabelSize::Small).truncate())
}

impl Viewer {
    pub(crate) fn cards(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let ids: Vec<_> = CARDS.iter().map(|card| card.id).collect();
        let arranged = match cx.try_global::<Layout>() {
            Some(layout) => layout.arranged(&ids),
            None => ids,
        };
        arranged
            .into_iter()
            .filter_map(|id| CARDS.iter().find(|card| card.id == id))
            .filter_map(|card| {
                let body = (card.body)(self, cx)?;
                Some(self.card_of(card, body, cx))
            })
            .collect()
    }

    fn card_of(&self, card: &'static Card, body: AnyElement, cx: &mut Context<Self>) -> AnyElement {
        let id = card.id;
        let minimized = cx
            .try_global::<Layout>()
            .is_some_and(|layout| layout.is_minimized(id));
        let colors = cx.theme().colors();
        let (icon, label) = if minimized {
            (IconName::ChevronRight, "Expand")
        } else {
            (IconName::ChevronDown, "Minimize")
        };
        let minimize = IconButton::new(SharedString::from(format!("minimize-{id}")), icon)
            .icon_size(IconSize::Small)
            .aria_label(label)
            .on_click(cx.listener(move |viewer, _, _, cx| {
                let done = layout::toggle(id, cx);
                viewer.layout_saved(done, cx);
            }));
        let dragged = Dragged {
            id,
            title: card.title,
        };
        let heading = h_flex()
            .id(id)
            .debug_selector(|| format!("heading-{id}"))
            .justify_between()
            .pl_3()
            .pr_1()
            .py_1()
            .cursor_grab()
            .on_drag(dragged, |dragged, _, _, cx| cx.new(|_| dragged.clone()))
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Icon::new(IconName::Menu)
                            .size(IconSize::XSmall)
                            .color(Color::Muted),
                    )
                    .child(small(card.title).weight(FontWeight::SEMIBOLD)),
            )
            .child(
                div()
                    .debug_selector(|| format!("minimize-{id}"))
                    .child(minimize),
            );
        v_flex()
            .debug_selector(|| format!("section-{id}"))
            .flex_none()
            .rounded_md()
            .border_1()
            .border_color(colors.border_variant)
            .bg(colors.editor_background)
            .drag_over::<Dragged>(|style, _, _, cx| {
                style.border_color(cx.theme().colors().text_accent)
            })
            .on_drop(cx.listener(move |viewer, dragged: &Dragged, _, cx| {
                let ids: Vec<_> = CARDS.iter().map(|card| card.id).collect();
                let done = layout::place(dragged.id, id, &ids, cx);
                viewer.layout_saved(done, cx);
            }))
            .child(heading)
            .when(!minimized, |this| {
                this.child(div().px_3().pb_3().child(body))
            })
            .into_any_element()
    }

    fn layout_saved(&mut self, done: Result<(), String>, cx: &mut Context<Self>) {
        if let Err(error) = done {
            self.fail(format!("could not keep the panel layout: {error}"), cx);
        }
        cx.notify();
    }

    fn model_details(&self, _: &mut Context<Self>) -> Option<AnyElement> {
        let path = self.current.as_deref()?;
        let bytes = self
            .current_held()
            .filter(|held| matches!(held.model, Some(Ok(_))))
            .map(|held| held.bytes);
        let format = path.extension().unwrap_or_default().to_string_lossy();
        let details = v_flex()
            .gap_2()
            .child(row("Name", file::name(path)))
            .child(row("Format", format.to_uppercase()))
            .child(row("Size", bytes.map_or("…".into(), file::size)));
        Some(details.into_any_element())
    }
}
