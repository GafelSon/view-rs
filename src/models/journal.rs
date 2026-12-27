//! What went wrong and what was done, since the app started. Nothing of it is
//! written to disk.

use gpui::Global;
use ui::{App, SharedString};

/// As many as are kept.
const MOST: usize = 200;

pub struct Entry {
    pub error: bool,
    /// The time of day.
    pub at: SharedString,
    pub text: SharedString,
}

/// Oldest first.
#[derive(Default)]
pub struct Journal {
    pub entries: Vec<Entry>,
}

impl Global for Journal {}

impl Journal {
    pub fn errors(cx: &App) -> usize {
        cx.try_global::<Self>().map_or(0, |journal| {
            journal.entries.iter().filter(|entry| entry.error).count()
        })
    }

    fn add(error: bool, text: impl Into<SharedString>, cx: &mut App) {
        let journal = cx.default_global::<Self>();
        journal.entries.push(Entry {
            error,
            at: chrono::Local::now().format("%H:%M:%S").to_string().into(),
            text: text.into(),
        });
        let over = journal.entries.len().saturating_sub(MOST);
        journal.entries.drain(..over);
    }
}

pub fn info(text: impl Into<SharedString>, cx: &mut App) {
    Journal::add(false, text, cx);
}

pub fn error(text: impl Into<SharedString>, cx: &mut App) {
    Journal::add(true, text, cx);
}

/// Unless the log has it already.
pub fn error_once(text: impl Into<SharedString>, cx: &mut App) {
    let text = text.into();
    let known = cx
        .try_global::<Journal>()
        .is_some_and(|journal| journal.entries.iter().any(|entry| entry.text == text));
    if !known {
        error(text, cx);
    }
}
