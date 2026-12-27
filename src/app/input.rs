//! Mouse and keys.

use gpui::{
    Context, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, ScrollEvent, Window,
};

use super::Viewer;
use crate::models::Camera;

impl Viewer {
    pub(crate) fn mouse_down(
        &mut self,
        event: &MouseDownEvent,
        _: &mut Window,
        _: &mut Context<Self>,
    ) {
        self.drag_from = Some(event.position);
    }

    pub(crate) fn mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // The button may have been released outside the window.
        if event.pressed_button != Some(MouseButton::Left) {
            self.drag_from = None;
            return;
        }
        if let Some(from) = self.drag_from.replace(event.position) {
            let moved = event.position - from;
            self.camera.rotate(f32::from(moved.x), f32::from(moved.y));
            cx.notify();
        }
    }

    pub(crate) fn scroll(
        &mut self,
        event: &ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let moved = event.delta.pixel_delta(window.line_height());
        self.camera.zoom(f32::from(moved.y));
        cx.notify();
    }

    pub(crate) fn key_down(
        &mut self,
        event: &KeyDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let held = event.keystroke.modifiers;
        match event.keystroke.key.as_str() {
            "f" if !held.modified() => {
                self.camera = Camera::default();
                cx.notify();
            }
            "o" if held.platform || held.control => self.choose_file(cx),
            _ => {}
        }
    }
}
