//! The list of themes.

use ui::{ListItem, ListItemSpacing, prelude::*};

use crate::app::{View, Viewer};
use crate::models::extension::Category;

impl Viewer {
    pub(crate) fn theme_selector(
        &self,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let selector = self.selector.as_ref()?;
        let rows: Vec<_> = selector
            .shown(cx)
            .into_iter()
            .enumerate()
            .map(|(index, name)| {
                let chosen = name.clone();
                let row = ListItem::new(index)
                    .inset(true)
                    .spacing(ListItemSpacing::Sparse)
                    .toggle_state(index == selector.marked)
                    .on_click(cx.listener(move |viewer, _, window, cx| {
                        viewer.close_selector(Some(chosen.clone()), window, cx);
                    }))
                    // The one in use.
                    .when(name == selector.before, |row| {
                        row.end_slot(Icon::new(IconName::Check).color(Color::Muted))
                    })
                    .child(Label::new(name.clone()));
                div().debug_selector(|| format!("theme-{name}")).child(row)
            })
            .collect();
        // The keys go here without a click, so the caret is always on.
        let caret = div()
            .w(px(2.))
            .h(rems_from_px(16_f32))
            .bg(cx.theme().players().local().cursor);
        let typed = if selector.query.is_empty() {
            h_flex()
                .child(caret)
                .child(Label::new("Select Theme...").color(Color::Placeholder))
        } else {
            h_flex()
                .child(Label::new(selector.query.clone()))
                .child(caret)
        };
        let border = cx.theme().colors().border_variant;
        let footer = h_flex()
            .p_2()
            .justify_between()
            .border_t_1()
            .border_color(border)
            .child(
                Button::new("theme-docs", "View Theme Docs")
                    .end_icon(
                        Icon::new(IconName::ArrowUpRight)
                            .size(IconSize::Small)
                            .color(Color::Muted),
                    )
                    // Themes are written as for Zed.
                    .on_click(|_, _, cx| cx.open_url("https://zed.dev/docs/themes")),
            )
            .child(div().debug_selector(|| "install-themes".into()).child(
                Button::new("install-themes", "Install Themes").on_click(cx.listener(
                    |viewer, _, window, cx| {
                        viewer.close_selector(None, window, cx);
                        viewer.category = Some(Category::Themes);
                        viewer.show(View::Extensions, cx);
                    },
                )),
            ));
        let picker = v_flex()
            .debug_selector(|| "theme-selector".into())
            .occlude()
            .w(px(544.))
            .max_h(px(480.))
            .elevation_3(cx)
            .on_mouse_down_out(cx.listener(|viewer, _, window, cx| {
                viewer.close_selector(None, window, cx);
            }))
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
                    .id("themes")
                    .debug_selector(|| "theme-list".into())
                    .track_scroll(&selector.scroll)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .py_1()
                    .children(rows),
            )
            .child(footer);
        Some(
            h_flex()
                .absolute()
                .top(px(80.))
                .w_full()
                .justify_center()
                .child(picker),
        )
    }
}
