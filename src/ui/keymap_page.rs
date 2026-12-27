//! Zed's keymap editor, for the commands of this app: a table of them with a
//! search, and a window that records new keys.

use gpui::{KeybindingKeystroke, Keystroke, OperatingSystem};
use ui::{Headline, HeadlineSize, Tooltip, prelude::*, text_for_keystrokes};

use crate::app::{
    Viewer,
    keys::{self, COMMANDS, Command},
};

pub(crate) fn shown(keys: &str, cx: &App) -> String {
    match keys::parse(keys) {
        Some(strokes) => text_for_keystrokes(&strokes, cx),
        None => keys.into(),
    }
}

/// As Zed draws them.
pub(crate) fn drawn(strokes: &[Keystroke]) -> ui::KeyBinding {
    let strokes: Vec<_> = strokes
        .iter()
        .cloned()
        .map(KeybindingKeystroke::from_keystroke)
        .collect();
    ui::KeyBinding::from_keystrokes(strokes.into(), false)
}

impl Viewer {
    pub(crate) fn keymap_page(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let query = self.key_query.to_lowercase();
        let found: Vec<_> = COMMANDS
            .iter()
            .filter(|command| {
                command.name.to_lowercase().contains(&query)
                    || keys::of(command, cx).iter().any(|keys| {
                        keys.contains(&query) || shown(keys, cx).to_lowercase().contains(&query)
                    })
            })
            .collect();
        let rows: Vec<_> = found
            .into_iter()
            .enumerate()
            .map(|(index, command)| self.key_row(index, command, cx))
            .collect();
        let empty = rows.is_empty().then(|| {
            div()
                .px_4()
                .py_1()
                .child(Label::new("No matching commands.").color(Color::Muted))
        });
        let colors = cx.theme().colors();
        let search = h_flex()
            .h_8()
            .flex_1()
            .min_w(px(220.))
            .px_2()
            .gap_2()
            .border_1()
            .border_color(colors.border)
            .rounded_md()
            .child(Icon::new(IconName::MagnifyingGlass).color(Color::Muted))
            .child(if self.key_query.is_empty() {
                Label::new("Search commands or keys...").color(Color::Placeholder)
            } else {
                Label::new(self.key_query.clone())
            });
        let border = colors.border_variant;
        let reset = Button::new("reset-keys", "Reset All")
            .style(ButtonStyle::Outlined)
            .size(ButtonSize::Medium)
            .on_click(cx.listener(|viewer, _, _, cx| {
                if let Err(error) = keys::reset_all(cx) {
                    viewer.fail(format!("could not keep the keys: {error}"), cx);
                }
                cx.notify();
            }));
        let head = |text| Label::new(text).size(LabelSize::Small).color(Color::Muted);
        v_flex()
            .debug_selector(|| "keymap-page".into())
            .flex_1()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .child(
                v_flex()
                    .p_4()
                    .gap_4()
                    .child(Headline::new("Keymap").size(HeadlineSize::Large))
                    .child(h_flex().gap_2().child(search).child(reset)),
            )
            .child(
                h_flex()
                    .px_4()
                    .py_1()
                    .gap_2()
                    .border_b_1()
                    .border_color(border)
                    .child(div().w_6().flex_none())
                    .child(div().flex_1().child(head("Action")))
                    .child(div().flex_1().child(head("Keystrokes")))
                    .child(div().w_16().flex_none().child(head("Source"))),
            )
            .child(
                v_flex()
                    .id("commands")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .children(rows)
                    .children(empty),
            )
    }

    pub(crate) fn key_row(
        &self,
        index: usize,
        command: &'static Command,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let keys = keys::of(command, cx);
        let shared = keys::sharing(command, &keys, cx);
        let strokes: Vec<_> = keys.iter().filter_map(|keys| keys::parse(keys)).collect();
        let source = if keys::is_changed(command, cx) {
            "User"
        } else {
            "Default"
        };
        let edit = IconButton::new(("edit-keys", index), IconName::Pencil)
            .icon_size(IconSize::Small)
            .icon_color(Color::Muted)
            .tooltip(Tooltip::text("Edit Keystrokes"))
            .on_click(cx.listener(move |viewer, _, _, cx| viewer.edit_keys(command, cx)));
        let colors = cx.theme().colors();
        h_flex()
            .id(("command", index))
            .px_4()
            .py_1()
            .gap_2()
            .flex_none()
            // Striped, as in Zed.
            .when(index % 2 == 1, |row| {
                row.bg(colors.elevated_surface_background)
            })
            .hover(|row| row.bg(colors.ghost_element_hover))
            .on_click(cx.listener(move |viewer, event: &gpui::ClickEvent, _, cx| {
                if event.click_count() == 2 {
                    viewer.edit_keys(command, cx);
                }
            }))
            .child(
                div()
                    .w_6()
                    .flex_none()
                    .debug_selector(move || format!("edit-{}", command.id))
                    .child(edit),
            )
            .child(div().flex_1().child(Label::new(command.name)))
            .child(
                h_flex()
                    .flex_1()
                    .gap_2()
                    .children(strokes.iter().map(|strokes| drawn(strokes)))
                    .when(!shared.is_empty(), |this| {
                        let others = format!("Also: {}", shared.join(", "));
                        this.child(
                            div()
                                .id("conflict")
                                .debug_selector(move || format!("conflict-{}", command.id))
                                .child(
                                    Icon::new(IconName::Warning)
                                        .size(IconSize::Small)
                                        .color(Color::Warning),
                                )
                                .tooltip(Tooltip::text(others)),
                        )
                    }),
            )
            .child(
                div()
                    .w_16()
                    .flex_none()
                    .child(Label::new(source).color(Color::Muted)),
            )
    }

    pub(crate) fn keys_window(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let editing = self.editing.as_ref()?;
        let command = editing.command;
        let recorded = (!editing.strokes.is_empty()).then(|| drawn(&editing.strokes));
        let shared = editing
            .strokes
            .iter()
            .map(|stroke| stroke.unparse(OperatingSystem::Mac))
            .collect::<Vec<_>>()
            .join(" ");
        let shared = keys::sharing(command, &[shared], cx);
        let now: Vec<_> = keys::of(command, cx)
            .iter()
            .filter_map(|keys| keys::parse(keys))
            .collect();
        let now = h_flex()
            .gap_2()
            .child(
                Label::new(if now.is_empty() {
                    "No keys now"
                } else {
                    "Now:"
                })
                .size(LabelSize::Small)
                .color(Color::Muted),
            )
            .children(now.iter().map(|strokes| drawn(strokes)));
        let colors = cx.theme().colors();
        let field = h_flex()
            .h_8()
            .px_2()
            .border_1()
            .border_color(colors.border_focused)
            .rounded_md()
            .child(match recorded {
                Some(keys) => keys.into_any_element(),
                None => Label::new("Press the new keys...")
                    .color(Color::Placeholder)
                    .into_any_element(),
            });
        let button = |id: &'static str, text: &'static str| {
            div()
                .debug_selector(move || id.into())
                .child(Button::new(id, text))
        };
        let footer = h_flex()
            .pt_2()
            .justify_between()
            .border_t_1()
            .border_color(colors.border_variant)
            .child(
                h_flex()
                    .gap_1()
                    .child(button("reset-one", "Reset to Default").on_mouse_up(
                        gpui::MouseButton::Left,
                        cx.listener(move |viewer, _, _, cx| viewer.keep_keys(command, None, cx)),
                    ))
                    .child(button("remove-keys", "Remove").on_mouse_up(
                        gpui::MouseButton::Left,
                        cx.listener(move |viewer, _, _, cx| {
                            viewer.keep_keys(command, Some(Vec::new()), cx)
                        }),
                    )),
            )
            .child(
                h_flex()
                    .gap_1()
                    .child(button("cancel-keys", "Cancel").on_mouse_up(
                        gpui::MouseButton::Left,
                        cx.listener(|viewer, _, _, cx| {
                            viewer.editing = None;
                            cx.notify();
                        }),
                    ))
                    .child(button("save-keys", "Save").on_mouse_up(
                        gpui::MouseButton::Left,
                        cx.listener(|viewer, _, _, cx| viewer.save_keys(cx)),
                    )),
            );
        let window = v_flex()
            .debug_selector(|| "keys-window".into())
            .occlude()
            .w(px(544.))
            .p_3()
            .gap_2()
            .elevation_3(cx)
            .child(Label::new(command.name))
            .child(now)
            .child(field)
            .when_some(editing.refused, |this, why| {
                this.child(Label::new(why).size(LabelSize::Small).color(Color::Error))
            })
            .when(!shared.is_empty(), |this| {
                this.child(
                    Label::new(format!("Also used by: {}", shared.join(", ")))
                        .size(LabelSize::Small)
                        .color(Color::Warning),
                )
            })
            .child(footer);
        Some(
            div()
                .absolute()
                .size_full()
                .occlude()
                .flex()
                .justify_center()
                .items_start()
                .pt(px(120.))
                .child(window),
        )
    }
}
