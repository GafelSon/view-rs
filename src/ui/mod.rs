//! What the window looks like.

mod blueprint;
mod cards;
mod diagnostics_page;
mod extensions_page;
mod file_picker;
pub(crate) mod inspector;
mod keymap_page;
mod lights;
mod navigator;
mod panel;
mod processor;
mod raytracing;
mod ribbon;
mod status_bar;
mod textures;
pub mod theme;
mod theme_selector;
mod toolbar;
mod viewport;
mod welcome;

use gpui::MouseButton;
use ui::prelude::*;

use crate::app::{OpenRecent1, OpenRecent2, OpenRecent3, OpenRecent4, OpenRecent5, View, Viewer};

impl Render for Viewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // A model that was closed or left takes its picture with it.
        let current = self.current_model().cloned();
        self.drawing.keep_only(current.as_ref(), window);
        self.keep_thumbnails(window);
        self.keep_blueprints(window);
        let ribbon = (!self.full_screen && !self.blueprint_full).then(|| self.ribbon(cx));
        let content = self.work_area(window, cx);
        let theme_selector = self.theme_selector(cx);
        let title_bar = self.title_bar(window, cx);
        let keys_window = self.keys_window(cx);
        // A press anywhere else closes the file picker.
        let backdrop = self.picker.is_some().then(|| {
            div().absolute().size_full().occlude().on_mouse_down(
                MouseButton::Left,
                cx.listener(|viewer, _, _, cx| {
                    viewer.picker = None;
                    cx.notify();
                }),
            )
        });
        let colors = cx.theme().colors();
        v_flex()
            .relative()
            .size_full()
            .track_focus(&self.focus)
            .on_drop(cx.listener(Self::drop_files))
            .on_action(cx.listener(Self::toggle_full_screen))
            .on_action(cx.listener(Self::toggle_right_dock))
            .on_action(cx.listener(Self::open_extensions))
            .on_action(cx.listener(Self::open_diagnostics))
            .on_action(cx.listener(Self::open_keymap))
            .on_action(cx.listener(|viewer, _: &OpenRecent1, _, cx| viewer.open_recent(0, cx)))
            .on_action(cx.listener(|viewer, _: &OpenRecent2, _, cx| viewer.open_recent(1, cx)))
            .on_action(cx.listener(|viewer, _: &OpenRecent3, _, cx| viewer.open_recent(2, cx)))
            .on_action(cx.listener(|viewer, _: &OpenRecent4, _, cx| viewer.open_recent(3, cx)))
            .on_action(cx.listener(|viewer, _: &OpenRecent5, _, cx| viewer.open_recent(4, cx)))
            .on_action(cx.listener(Self::toggle_theme_selector))
            .on_action(cx.listener(Self::toggle_file_picker))
            .on_action(cx.listener(Self::choose_files))
            .on_action(cx.listener(Self::close_file))
            .when(self.picker.is_some(), |root| {
                root.on_key_down(cx.listener(Self::file_key))
            })
            .when(
                self.selector.is_none() && self.picker.is_none() && self.view == View::Keymap,
                |root| root.on_key_down(cx.listener(Self::search_keys)),
            )
            // The theme selector takes the keys while it is open.
            .when(self.selector.is_some(), |root| {
                root.on_key_down(cx.listener(Self::theme_key))
            })
            .when(
                self.selector.is_none() && self.picker.is_none() && self.view == View::Extensions,
                |root| root.on_key_down(cx.listener(Self::search_extensions)),
            )
            .when(
                self.selector.is_none() && self.picker.is_none() && self.view == View::Models,
                |root| root.on_key_down(cx.listener(Self::model_key)),
            )
            .font(self.font.clone())
            .bg(colors.panel_background)
            .text_color(colors.text)
            .child(title_bar)
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .children(ribbon)
                    .child(content),
            )
            .children(theme_selector)
            .children(backdrop)
            .children(keys_window)
    }
}

pub(crate) fn small(text: &'static str) -> Label {
    Label::new(text).size(LabelSize::Small)
}
