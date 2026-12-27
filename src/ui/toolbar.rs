//! The title bar: the name, the file button and the menu.

use gpui::{Action as _, Anchor, FontWeight, MouseButton};
use ui::{ContextMenu, PopoverMenu, Tooltip, prelude::*, utils::platform_title_bar_height};

use super::{small, theme::GAP};
use crate::app::{OpenExtensions, OpenKeymap, ToggleThemeSelector, Viewer};

/// Room for the traffic lights and the space after them, from the title bar's padding.
pub(crate) const TRAFFIC_LIGHTS: Pixels = px(68.);

impl Viewer {
    pub(crate) fn title_bar(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        // The window is moved by what is not a button.
        let handle = |id: &'static str| {
            h_flex()
                .id(id)
                .h_full()
                .on_mouse_down(MouseButton::Left, |event, window, _| {
                    if event.click_count == 2 {
                        window.titlebar_double_click();
                    } else {
                        window.start_window_move();
                    }
                })
        };
        // The traffic lights are on its left.
        let title = handle("title")
            .pl(TRAFFIC_LIGHTS)
            .child(small("GAFVIEW").weight(FontWeight::SEMIBOLD));
        let files = self.file_button(cx);
        // With no line under it, the bar looks as tall as the space down to the
        // canvas box, so it takes that room and its items are centered in it.
        let height = platform_title_bar_height(window) + GAP;
        h_flex()
            .h(height)
            .flex_none()
            // 2 more than Zed leaves at each end of its title bar.
            .pl(px(14.))
            .pr(px(6.))
            .gap_2()
            .bg(cx.theme().colors().panel_background)
            .child(title)
            .child(files)
            .child(handle("handle").flex_1())
            .child(self.app_menu())
    }

    /// Only what works is in it.
    pub(crate) fn app_menu(&self) -> impl IntoElement + use<> {
        let focus = self.focus.clone();
        // The icon alone, with no box even under the pointer.
        let trigger = IconButton::new("menu", IconName::Settings)
            .icon_size(IconSize::Medium)
            .style(ButtonStyle::Transparent)
            .aria_label("Menu");
        let menu = PopoverMenu::new("app-menu")
            .trigger_with_tooltip(trigger, Tooltip::text("Menu"))
            .anchor(Anchor::TopRight)
            .menu(move |window, cx| {
                let focus = focus.clone();
                Some(ContextMenu::build(window, cx, |menu, _, _| {
                    menu.context(focus)
                        .action("Themes…", ToggleThemeSelector.boxed_clone())
                        .action("Extensions", OpenExtensions.boxed_clone())
                        .action("Keymap", OpenKeymap.boxed_clone())
                }))
            });
        div()
            .debug_selector(|| "app-menu".into())
            .flex_none()
            .child(menu)
    }
}
