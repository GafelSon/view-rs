//! The files opened lately.

use std::path::{Path, PathBuf};

use gpui::Global;
use serde::{Deserialize, Serialize};
use ui::App;

/// As many as are kept.
pub(crate) const MOST: usize = 20;

/// Newest first.
#[derive(Default, Serialize, Deserialize)]
pub struct Recent {
    #[serde(default)]
    pub files: Vec<PathBuf>,
    /// Without one, nothing is kept after the app quits.
    #[serde(skip)]
    store: Option<PathBuf>,
}

impl Global for Recent {}

impl Recent {
    pub fn read(store: PathBuf) -> Result<Self, String> {
        let mut recent: Self = match std::fs::read_to_string(&store) {
            Ok(text) => toml::from_str(&text).map_err(|error| error.to_string())?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(error) => return Err(error.to_string()),
        };
        recent.store = Some(store);
        Ok(recent)
    }

    fn save(&self) -> Result<(), String> {
        let Some(store) = &self.store else {
            return Ok(());
        };
        let text = toml::to_string(self).map_err(|error| error.to_string())?;
        std::fs::write(store, text).map_err(|error| error.to_string())
    }
}

/// Puts `path` first.
pub fn remember(path: &Path, cx: &mut App) -> Result<(), String> {
    let recent = cx.default_global::<Recent>();
    recent.files.retain(|file| file != path);
    recent.files.insert(0, path.into());
    recent.files.truncate(MOST);
    recent.save()
}

pub fn forget(path: &Path, cx: &mut App) -> Result<(), String> {
    let recent = cx.default_global::<Recent>();
    recent.files.retain(|file| file != path);
    recent.save()
}

/// As many recent files as Zed lists, each with a number.
pub(crate) const RECENT: usize = 5;

/// The newest of the recent files that are still there.
pub(crate) fn recent(cx: &App) -> Vec<PathBuf> {
    cx.try_global::<Recent>()
        .map(|recent| {
            recent
                .files
                .iter()
                .filter(|path| path.is_file())
                .take(RECENT)
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}
