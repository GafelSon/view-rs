//! An extension, as `extension.toml` describes it.

use std::path::PathBuf;

use serde::Deserialize;

/// The kinds of extension, each with a tab on the extensions page.
#[derive(Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Themes,
    /// What is seen and handled on the canvas.
    Viewport,
    /// Who draws the picture.
    Rendering,
    /// Cards of the right panel.
    Panel,
}

impl Category {
    pub const ALL: [Self; 4] = [Self::Themes, Self::Viewport, Self::Rendering, Self::Panel];

    pub fn name(self) -> &'static str {
        match self {
            Self::Themes => "Themes",
            Self::Viewport => "Viewport",
            Self::Rendering => "Rendering",
            Self::Panel => "Panels",
        }
    }
}

/// What `extension.toml` says, with the names Zed uses.
#[derive(Deserialize, Debug, Clone)]
pub struct Extension {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub authors: Vec<String>,
    /// What of the app it switches on.
    #[serde(default)]
    pub features: Vec<String>,
    /// As the manifest says it; ask `category()`.
    #[serde(default, rename = "category")]
    declared: Option<Category>,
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
    /// One that brings themes is of that kind without saying so.
    pub fn category(&self) -> Option<Category> {
        if self.themes.is_empty() {
            self.declared
        } else {
            Some(Category::Themes)
        }
    }

    /// `query` is in lower case.
    pub fn matches(&self, query: &str) -> bool {
        [&self.name, &self.description]
            .iter()
            .any(|text| text.to_lowercase().contains(query))
    }
}
