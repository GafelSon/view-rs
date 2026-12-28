use gpui::TestAppContext;

use crate::{
    services::{colors, extensions::Folders},
    tests::support::*,
};

#[test]
fn extensions_are_read_from_their_folders() {
    let folder = std::env::temp_dir().join(format!("gafview-test-{}", std::process::id()));
    for (name, text) in [
        ("b-broken", "name = "),
        ("a-good", "name = \"Good\"\nversion = \"1.0.0\""),
    ] {
        std::fs::create_dir_all(folder.join(name)).unwrap();
        std::fs::write(folder.join(name).join("extension.toml"), text).unwrap();
    }
    std::fs::create_dir_all(folder.join("c-not-one")).unwrap();

    let found = crate::services::extensions::read(&folder);
    std::fs::remove_dir_all(&folder).unwrap();

    assert_eq!(found.len(), 2);
    assert_eq!(found[0].as_ref().unwrap().name, "Good");
    assert!(found[1].as_ref().unwrap_err().contains("b-broken"));
    assert!(crate::services::extensions::read(&folder).is_empty());
}

#[test]
fn install_links_the_folder_and_uninstall_keeps_it() {
    use crate::services::extensions::{install, read, uninstall};

    let root = std::env::temp_dir().join(format!("gafview-install-{}", std::process::id()));
    let (mine, installed) = (root.join("mine"), root.join("installed"));
    std::fs::create_dir_all(&mine).unwrap();
    assert!(install(&mine, &installed).is_err(), "no extension.toml");
    let manifest = mine.join("extension.toml");
    std::fs::write(&manifest, "name = \"Mine\"\nversion = \"1.0.0\"").unwrap();

    install(&mine, &installed).unwrap();
    let extension = read(&installed).remove(0).unwrap();
    assert!(extension.linked);
    assert!(uninstall(&mine).is_err(), "a real folder stays");
    uninstall(&extension.folder).unwrap();
    assert!(read(&installed).is_empty());
    assert!(manifest.is_file());

    std::fs::remove_dir_all(&root).unwrap();
}

#[gpui::test]
fn an_extension_brings_its_themes_and_takes_them_away(cx: &mut TestAppContext) {
    start(cx);
    let bundled: Vec<_> = crate::services::extensions::read(&Folders::of_the_app().catalog)
        .into_iter()
        .flatten()
        .filter(|extension| !extension.themes.is_empty())
        .collect();
    assert_eq!(bundled.len(), 4);
    cx.update(|cx| {
        for extension in &bundled {
            assert!(colors::add(extension, cx).is_empty());
        }
        let ayu = bundled.iter().find(|e| e.name == "Ayu").unwrap();
        let has_ayu = |cx: &gpui::App| colors::names(cx).iter().any(|n| n == "Ayu Dark");
        assert!(has_ayu(cx));
        colors::remove(ayu, cx);
        assert!(!has_ayu(cx));
    });
}

#[test]
fn the_first_start_installs_every_extension() {
    let folder = Folder::new();
    let folders = Folders {
        installed: folder.path().join("installed"),
        ..Folders::of_the_app()
    };
    folders.prepare().unwrap();
    for feature in [
        "grid",
        "navigator",
        "opengl",
        "processor",
        "inspector",
        "textures",
        "lights",
        "raytracing",
        "blueprint",
    ] {
        assert!(folders.has(feature), "{feature}");
    }
}

#[test]
fn every_bundled_feature_has_a_category() {
    let found = crate::services::extensions::read(&Folders::of_the_app().catalog);
    for extension in found.iter().flatten().filter(|e| !e.features.is_empty()) {
        assert!(extension.category().is_some(), "{}", extension.name);
    }
}
