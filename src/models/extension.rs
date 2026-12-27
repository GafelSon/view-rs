//! An extension, as `extension.toml` describes it.

use std::path::PathBuf;

use serde::Deserialize;

/// What `extension.toml` says, with the names Zed uses.
#[derive(Deserialize, Debug, Clone)]
pub struct Extension {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub authors: Vec<String>,
    #[serde(skip)]
    pub folder: PathBuf,
    /// Installed as a link.
    #[serde(skip)]
    pub linked: bool,
    #[serde(skip)]
    pub installed: bool,
    /// The theme files in its `themes` folder.
    #[serde(skip)]
    pub themes: Vec<PathBuf>,
}

impl Extension {
    /// `query` is in lower case.
    pub fn matches(&self, query: &str) -> bool {
        [&self.name, &self.description]
            .iter()
            .any(|text| text.to_lowercase().contains(query))
    }
}
