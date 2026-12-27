//! The button next to the title and what it opens, as Zed's project picker: the
//! files of this window, the recent ones and a search through both.

use std::path::PathBuf;

use gpui::{anchored, deferred};
use ui::{
    ButtonLike, Divider, KeyBinding, ListItem, ListItemSpacing, ListSubHeader, TintColor, Tooltip,
    prelude::*,
};

use crate::{
    app::{OpenFiles, ToggleFilePicker, Viewer},
    services::recent as files,
    utils::file,
};

/// Longer names are cut in the button.
pub(crate) const NAME: usize = 40;

impl Viewer {
    /// The button, with the picker under it while it is open.
    pub(crate) fn file_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let name = match &self.current {
            Some(path) => util::truncate_and_trailoff(&file::name(path), NAME),
            None => "Open Recent File".into(),
        };
        let button = Button::new("file-picker-trigger", name)
            .label_size(LabelSize::Small)
            .when(self.current.is_none(), |button| button.color(Color::Muted))
            .toggle_state(self.picker.is_some())
            .selected_style(ButtonStyle::Tinted(TintColor::Accent))
            .tooltip(|_, cx| Tooltip::for_action("Recent Files", &ToggleFilePicker, cx))
            .on_click(cx.listener(|viewer, _, window, cx| {
                viewer.toggle_file_picker(&ToggleFilePicker, window, cx);
            }));
        let picker = self.file_picker(cx);
        div()
            .relative()
            .flex_none()
            .child(div().debug_selector(|| "file-button".into()).child(button))
            .when_some(picker, |this, picker| {
                this.child(
                    div()
                        .absolute()
                        .top_full()
                        .left_0()
                        .pt_1()
                        .child(deferred(anchored().snap_to_window().child(picker))),
                )
            })
    }

    pub(crate) fn file_picker(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let picker = self.picker.as_ref()?;
        let (open, recent) = self.listed(cx);
        let mut rows: Vec<AnyElement> = Vec::new();
        // Headers are not rows to mark, so the scroll counts them apart.
        let mut shown = 0;
        let sections = [("This Window", open, true), ("Recent Files", recent, false)];
        for (title, paths, here) in sections {
            if paths.is_empty() {
                continue;
            }
            let divided = !rows.is_empty();
            let mut section = vec![
                v_flex()
                    .w_full()
                    .gap_1()
                    .when(divided, |this| this.mt_1().child(Divider::horizontal()))
                    .child(ListSubHeader::new(title).inset(true))
                    .into_any_element(),
            ];
            for path in paths {
                section.push(self.file_row(shown, path, here, picker.marked, cx));
                shown += 1;
            }
            rows.extend(section);
        }
        if rows.is_empty() {
            let text = if picker.query.is_empty() {
                "No files opened yet"
            } else {
                "No matches"
            };
            rows.push(
                div()
                    .px_3()
                    .py_1()
                    .child(Label::new(text).color(Color::Muted))
                    .into_any_element(),
            );
        }
        let caret = div()
            .w(px(2.))
            .h(rems_from_px(16_f32))
            .bg(cx.theme().players().local().cursor);
        let typed = if picker.query.is_empty() {
            h_flex()
                .child(caret)
                .child(Label::new("Search files…").color(Color::Placeholder))
        } else {
            h_flex()
                .child(Label::new(picker.query.clone()))
                .child(caret)
        };
        let border = cx.theme().colors().border_variant;
        let open_local = ButtonLike::new("open-local-files")
            .child(
                h_flex()
                    .w_full()
                    .justify_between()
                    .child(Label::new("Open Local Files"))
                    .child(KeyBinding::for_action(&OpenFiles, cx)),
            )
            .on_click(cx.listener(|viewer, _, window, cx| {
                viewer.choose_files(&OpenFiles, window, cx);
            }));
        Some(
            v_flex()
                .debug_selector(|| "file-picker".into())
                .occlude()
                .w(px(300.))
                .max_h(px(480.))
                .elevation_3(cx)
                .child(
                    div()
                        .px_3()
                        .py_2()
                        .border_b_1()
                        .border_color(border)
                        .child(typed),
                )
                .child(
                    v_flex()
                        .id("files")
                        .track_scroll(&picker.scroll)
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .py_1()
                        .children(rows),
                )
                .child(
                    div()
                        .debug_selector(|| "open-local-files".into())
                        .p_1p5()
                        .border_t_1()
                        .border_color(border)
                        .child(open_local),
                ),
        )
    }

    pub(crate) fn file_row(
        &self,
        index: usize,
        path: PathBuf,
        here: bool,
        marked: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let name = file::name(&path);
        let full = path.display().to_string();
        let (chosen, removed) = (path.clone(), path.clone());
        let hint = if here {
            "Close File"
        } else {
            "Remove from Recent Files"
        };
        let remove = IconButton::new(("remove-file", index), IconName::Close)
            .icon_size(IconSize::Small)
            .tooltip(Tooltip::text(hint))
            .on_click(cx.listener(move |viewer, _, _, cx| {
                if here {
                    viewer.close_held(&removed, cx);
                } else if let Err(error) = files::forget(&removed, cx) {
                    viewer.fail(format!("could not keep the recent files: {error}"), cx);
                }
                cx.notify();
            }));
        let selector = if here { "open" } else { "recent" };
        let remove_name = name.clone();
        let row = ListItem::new(index)
            .inset(true)
            .spacing(ListItemSpacing::Sparse)
            .toggle_state(index == marked)
            .tooltip(Tooltip::text(full))
            .on_click(cx.listener(move |viewer, _, _, cx| viewer.pick(chosen.clone(), cx)))
            .end_slot(
                div()
                    .debug_selector(move || format!("remove-{remove_name}"))
                    .child(remove),
            )
            .show_end_slot_on_hover()
            .child(
                h_flex()
                    .gap_1()
                    .child(Label::new(name.clone()))
                    // The one on the canvas.
                    .when(self.current.as_ref() == Some(&path), |this| {
                        this.child(
                            Icon::new(IconName::Check)
                                .size(IconSize::Small)
                                .color(Color::Accent),
                        )
                    }),
            );
        div()
            .debug_selector(move || format!("{selector}-{name}"))
            .child(row)
            .into_any_element()
    }
}
