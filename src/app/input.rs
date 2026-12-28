//! Keys typed into the searches, and keys being recorded.

use gpui::{KeyDownEvent, Keystroke};
use ui::prelude::*;

use super::{Viewer, keymap::MOST_STROKES};
use crate::{models::Camera, services::colors};

/// A key that types something would be taken from the searches.
pub(crate) fn types(stroke: &Keystroke) -> bool {
    let held = stroke.modifiers;
    let printable =
        stroke.key.chars().count() == 1 || ["space", "backspace"].contains(&stroke.key.as_str());
    printable && !(held.platform || held.control || held.alt)
}

impl Viewer {
    /// `F` returns the model to its starting angle and zoom.
    pub(crate) fn model_key(
        &mut self,
        event: &KeyDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &event.keystroke;
        if key.key == "f" && !key.modifiers.modified() {
            self.camera = Camera::default();
            self.drag_from = None;
            cx.notify();
        }
    }

    pub(crate) fn file_key(
        &mut self,
        event: &KeyDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &event.keystroke;
        if key.modifiers.platform || key.modifiers.control {
            return;
        }
        let (mut listed, recent) = self.listed(cx);
        listed.extend(recent);
        let Some(picker) = &mut self.picker else {
            return;
        };
        match key.key.as_str() {
            "escape" => self.picker = None,
            "enter" => {
                if let Some(path) = listed.get(picker.marked).cloned() {
                    self.pick(path, cx);
                }
            }
            "up" => picker.marked = picker.marked.saturating_sub(1),
            "down" => picker.marked = (picker.marked + 1).min(listed.len().saturating_sub(1)),
            "backspace" => {
                picker.query.pop();
                picker.marked = 0;
            }
            _ => match &key.key_char {
                Some(text) if !text.chars().any(char::is_control) => {
                    picker.query.push_str(text);
                    picker.marked = 0;
                }
                _ => return,
            },
        }
        if let Some(picker) = &self.picker {
            picker.scroll.scroll_to_item(picker.marked);
        }
        cx.notify();
    }

    pub(crate) fn theme_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(selector) = &mut self.selector else {
            return;
        };
        let key = &event.keystroke;
        if key.modifiers.platform || key.modifiers.control {
            return;
        }
        let shown = selector.shown(cx);
        match key.key.as_str() {
            "escape" => return self.close_selector(None, window, cx),
            "enter" => {
                let marked = shown.get(selector.marked).cloned();
                return self.close_selector(marked, window, cx);
            }
            "up" => selector.marked = selector.marked.saturating_sub(1),
            "down" => selector.marked = (selector.marked + 1).min(shown.len().saturating_sub(1)),
            "backspace" => {
                selector.query.pop();
                selector.marked = 0;
            }
            _ => match &key.key_char {
                Some(text) if !text.chars().any(char::is_control) => {
                    selector.query.push_str(text);
                    selector.marked = 0;
                }
                _ => return,
            },
        }
        selector.scroll.scroll_to_item(selector.marked);
        if let Some(name) = selector.shown(cx).get(selector.marked) {
            colors::preview(name, cx);
        }
        cx.notify();
    }

    /// Typing on the page searches. Plain keys only: no paste, no input methods.
    pub(crate) fn search_extensions(
        &mut self,
        event: &KeyDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &event.keystroke;
        if key.modifiers.platform || key.modifiers.control || key.modifiers.function {
            return;
        }
        match key.key.as_str() {
            "backspace" => _ = self.query.pop(),
            "escape" if !key.modifiers.shift => self.query.clear(),
            _ => match &key.key_char {
                Some(text) if !text.chars().any(char::is_control) => self.query.push_str(text),
                _ => return,
            },
        }
        cx.notify();
    }

    /// Typing on the page searches names and keys.
    pub(crate) fn search_keys(
        &mut self,
        event: &KeyDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &event.keystroke;
        if key.modifiers.platform || key.modifiers.control {
            return;
        }
        match key.key.as_str() {
            "backspace" => _ = self.key_query.pop(),
            "escape" => self.key_query.clear(),
            _ => match &key.key_char {
                Some(text) if !text.chars().any(char::is_control) => self.key_query.push_str(text),
                _ => return,
            },
        }
        cx.notify();
    }

    pub(crate) fn record(&mut self, stroke: &Keystroke, cx: &mut Context<Self>) {
        let Some(editing) = &mut self.editing else {
            return;
        };
        let bare = !stroke.modifiers.modified();
        // Alone, Escape leaves and Enter saves.
        if bare && stroke.key == "escape" && editing.strokes.is_empty() {
            self.editing = None;
        } else if bare && stroke.key == "enter" && !editing.strokes.is_empty() {
            self.save_keys(cx);
        } else if editing.strokes.is_empty() && types(stroke) {
            editing.refused = Some("Hold ⌘, ⌃ or ⌥ with it, or it cannot be typed any more.");
        } else {
            if editing.strokes.len() == MOST_STROKES {
                editing.strokes.clear();
            }
            editing.strokes.push(stroke.clone());
            editing.refused = None;
        }
        cx.notify();
    }
}
