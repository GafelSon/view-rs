//! Changing the keys of a command.

use gpui::{Keystroke, OperatingSystem, Subscription};
use ui::prelude::*;

use super::{
    Viewer,
    keys::{self, Command},
};
use crate::models::journal;

/// As long as Zed's chords get.
pub(crate) const MOST_STROKES: usize = 2;

/// The window that records the keys of one command.
pub(crate) struct Editing {
    pub(crate) command: &'static Command,
    pub(crate) strokes: Vec<Keystroke>,
    pub(crate) refused: Option<&'static str>,
    /// Takes every key before it can do anything, while this is open.
    pub(crate) _recording: Subscription,
}

impl Viewer {
    pub(crate) fn edit_keys(&mut self, command: &'static Command, cx: &mut Context<Self>) {
        let viewer = cx.weak_entity();
        let recording = cx.intercept_keystrokes(move |event, _, cx| {
            cx.stop_propagation();
            _ = viewer.update(cx, |viewer, cx| viewer.record(&event.keystroke, cx));
        });
        self.editing = Some(Editing {
            command,
            strokes: Vec::new(),
            refused: None,
            _recording: recording,
        });
        cx.notify();
    }

    pub(crate) fn keep_keys(
        &mut self,
        command: &'static Command,
        keys: Option<Vec<String>>,
        cx: &mut Context<Self>,
    ) {
        self.editing = None;
        match keys::set(command, keys, cx) {
            Ok(()) => journal::info(format!("Keys changed: {}", command.name), cx),
            Err(error) => self.fail(format!("could not keep the keys: {error}"), cx),
        }
        cx.notify();
    }

    pub(crate) fn save_keys(&mut self, cx: &mut Context<Self>) {
        let Some(editing) = &self.editing else {
            return;
        };
        if editing.strokes.is_empty() {
            return;
        }
        let keys: Vec<_> = editing
            .strokes
            .iter()
            .map(|stroke| stroke.unparse(OperatingSystem::Mac))
            .collect();
        self.keep_keys(editing.command, Some(vec![keys.join(" ")]), cx);
    }
}
