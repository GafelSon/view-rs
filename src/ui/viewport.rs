//! The canvas, the right panel beside it, and the edge between them.

use gpui::{
    DragMoveEvent, Empty, ExternalPaths, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ScrollEvent, canvas,
};
use ui::{Tooltip, prelude::*};

use super::{
    panel::panel,
    theme::{GAP, Look, NAV},
};
use crate::{
    app::{PANEL, ResizeCanvas, ToggleFullScreen, Tool, View, Viewer},
    models::journal,
};

/// With less of the panel left uncovered, the buttons under it are out of reach.
pub(crate) const BUTTONS: Pixels = px(60.);

/// This near its start, the canvas edge is pulled toward it.
pub(crate) const MAGNET: Pixels = px(16.);

/// As wide as Zed's dock handle.
pub(crate) const HANDLE: Pixels = px(6.);

/// Where the edge goes for a pointer that asks for `room`. Near the start it
/// lags behind the pointer, the more the nearer, and it never jumps.
pub(crate) fn pulled(room: Pixels) -> Pixels {
    let away = room - PANEL;
    if away.abs() >= MAGNET {
        return room;
    }
    PANEL + away * (away.abs() / MAGNET)
}

/// The widest the right panel gets: half of the window.
pub(crate) fn most_room(window: &Window) -> Pixels {
    window.viewport_size().width / 2.
}

impl Viewer {
    /// The panel, the canvas over it, and the handle between them.
    pub(crate) fn work_area(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        // The window may have become narrower since the drag.
        let most = most_room(window);
        let room = self.right_room.min(most).max(px(0.));
        let area = div()
            .relative()
            .flex_1()
            .min_w_0()
            .on_drag_move(cx.listener(Self::resize_canvas));
        if self.blueprint_full {
            let page = self.blueprint_page(cx);
            return area.child(page.absolute().top_0().bottom(GAP).left(GAP).right(GAP));
        }
        // Without the panel its buttons have nowhere else to be.
        let no_panel = self.full_screen || !self.right_open || room < BUTTONS;
        let canvas = self
            .canvas(no_panel, cx)
            .debug_selector(|| "canvas-box".into())
            .absolute()
            .top_0()
            .bottom(GAP);
        if self.full_screen {
            return area.child(canvas.left(GAP).right(GAP));
        }
        if !self.right_open {
            return area.child(canvas.left_0().right(GAP));
        }
        let handle = div()
            .id("resize-canvas")
            .debug_selector(|| "resize-handle".into())
            .absolute()
            .top_0()
            .bottom(GAP)
            .right(room + GAP - HANDLE / 2.)
            .w(HANDLE)
            .occlude()
            .cursor_col_resize()
            .on_drag(ResizeCanvas, |_, _, _, cx| cx.new(|_| Empty))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|viewer, event: &MouseUpEvent, _, cx| {
                    if event.click_count == 2 {
                        viewer.right_room = PANEL;
                        cx.notify();
                    }
                }),
            );
        let status_bar = self.status_bar(cx).into_any_element();
        let empty = self
            .current
            .is_none()
            .then(|| self.empty_panel(cx).into_any_element());
        let cards = self.cards(cx);
        let panel = panel(room.max(PANEL), cards, status_bar, empty, cx);
        area.child(panel)
            // The ribbon leaves room of its own on the left.
            .child(canvas.left_0().right(room + GAP))
            .child(handle)
    }

    pub(crate) fn canvas(&self, with_buttons: bool, cx: &mut Context<Self>) -> Div {
        let page = match self.view {
            View::Extensions => self.extensions_page(cx).into_any_element(),
            View::Diagnostics => self.diagnostics_page(cx).into_any_element(),
            View::Keymap => self.keymap_page(cx).into_any_element(),
            View::Models if self.current.is_none() => self.empty_canvas(cx).into_any_element(),
            View::Models => match self.canvas_text() {
                Some((text, color)) => h_flex()
                    .flex_1()
                    .justify_center()
                    .child(Label::new(text).color(color))
                    .into_any_element(),
                None => self.model(cx).into_any_element(),
            },
        };
        v_flex()
            // Nothing under it gets the pointer.
            .occlude()
            .island(cx)
            .on_drop(cx.listener(Self::drop_files))
            .drag_over::<ExternalPaths>(|style, _, _, cx| {
                style.bg(cx.theme().colors().drop_target_background)
            })
            .child(self.canvas_nav(with_buttons, cx))
            .child(v_flex().flex_1().min_h_0().child(page))
    }

    /// The model on the canvas, in all the room under the bar.
    fn model(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let viewer = cx.entity();
        let navigator = self.navigator(cx);
        let model = div()
            .size_full()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|viewer, event: &MouseDownEvent, _, _| {
                    viewer.tool = Tool::Orbit;
                    viewer.drag_from = Some(event.position);
                }),
            )
            // Pressing the wheel and dragging moves the model.
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(|viewer, event: &MouseDownEvent, _, _| {
                    viewer.tool = Tool::Pan;
                    viewer.drag_from = Some(event.position);
                }),
            )
            .on_scroll(cx.listener(Self::zoom_model))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, cx| {
                        viewer.update(cx, |viewer, cx| {
                            if let Some(model) = viewer.current_model().cloned() {
                                let failed = viewer.drawing.paint(
                                    &model,
                                    viewer.camera,
                                    bounds,
                                    window,
                                    cx.has_active_drag(),
                                    viewer.drag_from.is_some(),
                                );
                                if let Some(reason) = failed {
                                    let reason = format!("{reason}. The CPU draws instead.");
                                    journal::error_once(reason, cx);
                                }
                            }
                        })
                    },
                )
                .size_full(),
            );
        // The drag is followed here, so that it goes on over the controls.
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .on_mouse_move(cx.listener(Self::turn_model))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::release_turn))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::release_turn))
            .on_mouse_up(MouseButton::Middle, cx.listener(Self::release_turn))
            .on_mouse_up_out(MouseButton::Middle, cx.listener(Self::release_turn))
            .child(model)
            .children(navigator)
    }

    pub(crate) fn turn_model(
        &mut self,
        event: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The button may have been released outside the window.
        if !matches!(
            event.pressed_button,
            Some(MouseButton::Left | MouseButton::Middle)
        ) {
            if self.drag_from.take().is_some() {
                cx.notify();
            }
            return;
        }
        if let Some(from) = self.drag_from.replace(event.position) {
            let moved = event.position - from;
            let (dx, dy) = (f32::from(moved.x), f32::from(moved.y));
            match self.tool {
                Tool::Orbit => self.camera.rotate(dx, dy),
                Tool::Zoom => self.camera.zoom(-dy), // up enlarges
                Tool::Pan => self.camera.move_by(dx, dy, self.drawing.side),
            }
            cx.notify();
        }
    }

    pub(crate) fn release_turn(
        &mut self,
        _: &MouseUpEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.drag_from.take().is_some() {
            cx.notify();
        }
    }

    pub(crate) fn zoom_model(
        &mut self,
        event: &ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let moved = event.delta.pixel_delta(window.line_height());
        self.camera.zoom(f32::from(moved.y));
        cx.notify();
    }

    /// Looks and works like the toolbar of Zed's agent panel.
    pub(crate) fn canvas_nav(
        &self,
        with_buttons: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let buttons = with_buttons.then(|| (self.diagnostics_button(cx), self.dock_button(cx)));
        let (icon, text) = if self.full_screen {
            (IconName::Minimize, "Disable Full Screen")
        } else {
            (IconName::Maximize, "Enable Full Screen")
        };
        let full_screen = IconButton::new("toggle-full-screen", icon)
            .icon_size(IconSize::Small)
            .toggle_state(self.full_screen)
            .aria_label(text)
            .tooltip(move |_, cx| Tooltip::for_action(text, &ToggleFullScreen, cx))
            .on_click(cx.listener(|viewer, _, window, cx| {
                viewer.toggle_full_screen(&ToggleFullScreen, window, cx);
            }));
        let colors = cx.theme().colors();
        h_flex()
            .h(NAV)
            .flex_none()
            .justify_end()
            .px_1()
            .gap_1()
            .border_b_1()
            .border_color(colors.border)
            .bg(colors.tab_bar_background)
            .island_top()
            .when_some(buttons, |this, (diagnostics, dock)| {
                this.child(diagnostics).child(dock)
            })
            .child(full_screen)
    }

    pub(crate) fn resize_canvas(
        &mut self,
        drag: &DragMoveEvent<ResizeCanvas>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let room = drag.bounds.right() - drag.event.position.x - GAP;
        let most = most_room(window);
        let room = pulled(room);
        self.right_room = room.min(most).max(px(0.));
        cx.notify();
    }
}
