//! How the cards of the right panel are arranged.

use std::{collections::BTreeSet, path::PathBuf};

use gpui::Global;
use serde::{Deserialize, Serialize};
use ui::App;

/// Cards are named by their ids. One that is not shown now keeps its place.
#[derive(Default, Serialize, Deserialize)]
pub struct Layout {
    #[serde(default)]
    order: Vec<String>,
    #[serde(default)]
    minimized: BTreeSet<String>,
    /// Without one, nothing is kept after the app quits.
    #[serde(skip)]
    store: Option<PathBuf>,
}

impl Global for Layout {}

impl Layout {
    pub fn read(store: PathBuf) -> Result<Self, String> {
        let mut layout: Self = match std::fs::read_to_string(&store) {
            Ok(text) => toml::from_str(&text).map_err(|error| error.to_string())?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(error) => return Err(error.to_string()),
        };
        layout.store = Some(store);
        Ok(layout)
    }

    fn save(&self) -> Result<(), String> {
        let Some(store) = &self.store else {
            return Ok(());
        };
        let text = toml::to_string(self).map_err(|error| error.to_string())?;
        std::fs::write(store, text).map_err(|error| error.to_string())
    }

    /// `ids` as arranged. Those never moved follow, in the order given.
    pub(crate) fn arranged<'a>(&self, ids: &[&'a str]) -> Vec<&'a str> {
        let mut ids = ids.to_vec();
        ids.sort_by_key(|id| {
            let place = self.order.iter().position(|kept| kept == id);
            place.unwrap_or(usize::MAX)
        });
        ids
    }

    pub(crate) fn is_minimized(&self, id: &str) -> bool {
        self.minimized.contains(id)
    }
}

pub(crate) fn toggle(id: &str, cx: &mut App) -> Result<(), String> {
    let layout = cx.default_global::<Layout>();
    if !layout.minimized.remove(id) {
        layout.minimized.insert(id.into());
    }
    layout.save()
}

/// Puts card `id` where `onto` is: after it when moving down, before it when
/// moving up. `ids` are all the cards there are.
pub(crate) fn place(id: &str, onto: &str, ids: &[&str], cx: &mut App) -> Result<(), String> {
    let layout = cx.default_global::<Layout>();
    let mut order: Vec<String> = layout.arranged(ids).into_iter().map(Into::into).collect();
    let find = |name: &str| order.iter().position(|kept| kept == name);
    let (Some(from), Some(to)) = (find(id), find(onto)) else {
        return Ok(());
    };
    let moved = order.remove(from);
    order.insert(to, moved);
    layout.order = order;
    layout.save()
}
