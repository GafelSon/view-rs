//! The bar at the bottom, with Zed's diagnostics and right dock buttons.

use ui::{ButtonLike, Divider, Tooltip, prelude::*};

use super::theme::{GAP, Look};
use crate::{
    app::{OpenDiagnostics, ToggleRightDock, View, Viewer},
    models::journal::Journal,
};

impl Viewer {
    /// Under the right panel, at its right end: a small island that ends level
    /// with the canvas box.
    pub(crate) fn status_bar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let diagnostics = self.diagnostics_button(cx);
        let dock = self.dock_button(cx);
        let buttons = h_flex().gap_1().child(diagnostics).child(dock);
        h_flex()
            .debug_selector(|| "status-bar".into())
            .flex_none()
            .justify_end()
            .pr(GAP)
            .pb(GAP)
            .child(buttons.px_1().py_1().island(cx))
    }

    pub(crate) fn diagnostics_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let errors = Journal::errors(cx);
        let found = h_flex().gap_1().map(|this| {
            if errors == 0 {
                this.child(Icon::new(IconName::Check).size(IconSize::Small))
            } else {
                this.child(
                    Icon::new(IconName::XCircle)
                        .size(IconSize::Small)
                        .color(Color::Error),
                )
                .child(Label::new(errors.to_string()).size(LabelSize::Small))
            }
        });
        let state = if errors == 0 {
            "no-errors"
        } else {
            "some-errors"
        };
        let found = found.debug_selector(move || state.into());
        let button = ButtonLike::new("diagnostics")
            .child(found)
            .toggle_state(self.view == View::Diagnostics)
            .tooltip(|_, cx| Tooltip::for_action("Diagnostics", &OpenDiagnostics, cx))
            .on_click(cx.listener(|viewer, _, window, cx| {
                viewer.open_diagnostics(&OpenDiagnostics, window, cx);
            }));
        div()
            .debug_selector(|| "diagnostics-button".into())
            .child(button)
    }

    /// With the separator that stands before it.
    pub(crate) fn dock_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let shown = self.right_open && !self.full_screen;
        let (icon, text) = if shown {
            (IconName::ThreadsSidebarRightOpen, "Close Right Dock")
        } else {
            (IconName::ThreadsSidebarRightClosed, "Open Right Dock")
        };
        let dock = IconButton::new("toggle-right-dock", icon)
            .icon_size(IconSize::Small)
            .aria_label(text)
            .tooltip(move |_, cx| Tooltip::for_action(text, &ToggleRightDock, cx))
            .on_click(cx.listener(|viewer, _, window, cx| {
                viewer.toggle_right_dock(&ToggleRightDock, window, cx);
            }));
        h_flex()
            .gap_1()
            .child(div().h_4().child(Divider::vertical()))
            .child(div().debug_selector(|| "dock-button".into()).child(dock))
    }
}
