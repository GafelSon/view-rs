//! The extensions on disk. So far they can bring themes; no code of theirs runs.
//! As in Zed, installing one you are writing links to its folder.

use std::{
    fs,
    path::{Path, PathBuf},
};

use gpui::Global;

use crate::models::extension::Extension;

pub(crate) fn read_one(manifest: &Path) -> Result<Extension, String> {
    let reason = |error: String| format!("{}: {error}", manifest.display());
    let text = fs::read_to_string(manifest).map_err(|error| reason(error.to_string()))?;
    let mut extension: Extension =
        toml::from_str(&text).map_err(|error| reason(error.to_string()))?;
    extension.folder = manifest.parent().map(Path::to_path_buf).unwrap_or_default();
    extension.linked = extension.folder.is_symlink();
    if let Ok(entries) = fs::read_dir(extension.folder.join("themes")) {
        extension.themes = entries
            .filter_map(|entry| Some(entry.ok()?.path()))
            .filter(|path| path.extension().is_some_and(|kind| kind == "json"))
            .collect();
        extension.themes.sort();
    }
    Ok(extension)
}

/// Links the extension in `from` into `folder`.
pub fn install(from: &Path, folder: &Path) -> Result<Extension, String> {
    read_one(&from.join("extension.toml"))?;
    let name = from.file_name().ok_or("that folder has no name")?;
    fs::create_dir_all(folder)
        .and_then(|()| std::os::unix::fs::symlink(from, folder.join(name)))
        .map_err(|error| format!("could not install {}: {error}", from.display()))?;
    read_one(&folder.join(name).join("extension.toml"))
}

/// Removes the link, never what it points to.
pub fn uninstall(link: &Path) -> Result<(), String> {
    if !link.is_symlink() {
        return Err(format!("{} is not an installed link", link.display()));
    }
    fs::remove_file(link).map_err(|error| format!("could not uninstall: {error}"))
}

/// Where extensions are. `catalog` holds those that come with the app;
/// `installed` holds a link for each one in use.
#[derive(Clone)]
pub struct Folders {
    pub catalog: PathBuf,
    pub installed: PathBuf,
}

impl Global for Folders {}

impl Folders {
    /// Where they are while this is a prototype.
    pub fn of_the_app() -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        Self {
            catalog: root.join("extensions"),
            installed: root.join("installed"),
        }
    }

    /// At the first start, installs all of the catalog.
    pub fn prepare(&self) -> Result<(), String> {
        if self.installed.exists() {
            return Ok(());
        }
        fs::create_dir_all(&self.installed).map_err(|error| error.to_string())?;
        for extension in read(&self.catalog).iter().flatten() {
            install(&extension.folder, &self.installed)?;
        }
        Ok(())
    }

    /// Whether an installed extension switches `feature` on.
    pub fn has(&self, feature: &str) -> bool {
        let found = read(&self.installed);
        let mut all = found.iter().flatten();
        all.any(|extension| extension.features.iter().any(|f| f == feature))
    }

    /// The installed ones, then those of the catalog that are not.
    pub fn list(&self) -> Vec<Result<Extension, String>> {
        let mut all = read(&self.installed);
        for extension in all.iter_mut().flatten() {
            extension.installed = true;
        }
        let available = read(&self.catalog).into_iter().filter(|found| {
            found.as_ref().is_ok_and(|extension| {
                let name = extension.folder.file_name().unwrap_or_default();
                !self.installed.join(name).exists()
            })
        });
        all.extend(available);
        all.sort_by_key(|found| found.as_ref().ok().map(|e| e.name.to_lowercase()));
        all
    }
}

/// One entry for each folder with an `extension.toml`, in the order of the
/// folder names. A file that cannot be read gives the reason.
pub fn read(folder: &Path) -> Vec<Result<Extension, String>> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut manifests: Vec<PathBuf> = entries
        .filter_map(|entry| Some(entry.ok()?.path().join("extension.toml")))
        .filter(|manifest| manifest.is_file())
        .collect();
    manifests.sort();
    manifests
        .iter()
        .map(|manifest| read_one(manifest))
        .collect()
}
