//! What the tests share.

use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

use gpui::{Bounds, Pixels};
use gpui::{
    Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext, VisualTestContext, font,
    point, px,
};
use ui::ActiveTheme as _;

use crate::{
    app::{Viewer, init},
    services::extensions::{self, Folders},
};

/// Starts with the themes installed and every feature off, in a folder of this
/// test's own.
pub(crate) fn start(cx: &mut TestAppContext) {
    static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let count = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let installed = std::env::temp_dir().join(format!("gafview-{}-{count}", std::process::id()));
    _ = std::fs::remove_dir_all(&installed);
    let folders = Folders {
        installed,
        ..Folders::of_the_app()
    };
    cx.update(|cx| init(folders.clone(), cx).unwrap());
    for extension in extensions::read(&folders.installed).iter().flatten() {
        if !extension.features.is_empty() {
            extensions::uninstall(&extension.folder).unwrap();
        }
    }
}

pub(crate) fn open(cx: &mut TestAppContext) -> &mut VisualTestContext {
    start(cx);
    let (_, cx) = cx.add_window_view(|window, cx| Viewer::new(font("Helvetica"), window, cx));
    cx.run_until_parked();
    cx
}

pub(crate) fn shows(cx: &mut VisualTestContext, icon: &'static str) -> bool {
    cx.debug_bounds(icon).is_some()
}

pub(crate) fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.run_until_parked();
    cx.debug_bounds(name).unwrap()
}

/// Drags the canvas edge sideways by `by`.
pub(crate) fn drag_edge(cx: &mut VisualTestContext, by: f32) {
    let from = bounds(cx, "resize-handle").center();
    let to = point(from.x + px(by), from.y);
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    for position in [point(from.x + px(by / 2.), from.y), to] {
        cx.simulate_mouse_move(position, MouseButton::Left, Modifiers::none());
    }
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
}

pub(crate) fn double_click_edge(cx: &mut VisualTestContext) {
    let position = bounds(cx, "resize-handle").center();
    cx.simulate_event(MouseDownEvent {
        position,
        button: MouseButton::Left,
        click_count: 2,
        ..Default::default()
    });
    cx.simulate_event(MouseUpEvent {
        position,
        button: MouseButton::Left,
        click_count: 2,
        ..Default::default()
    });
}

pub(crate) fn theme_name(cx: &mut VisualTestContext) -> String {
    cx.run_until_parked();
    cx.update(|_, cx| cx.theme().name.to_string())
}

/// Model files in a folder of this test's own, one triangle each.
pub(crate) fn models(names: &[&str]) -> Vec<PathBuf> {
    let folder = Folder::new().keep();
    names
        .iter()
        .map(|name| write_model(&folder, name, r#"{"mesh":0}"#, 3))
        .collect()
}

pub(crate) fn click(cx: &mut VisualTestContext, name: &'static str) {
    let at = bounds(cx, name).center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

/// The corners of one triangle that faces the viewer.
pub const TRIANGLE: [f32; 9] = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];

/// A new folder that is deleted at the end of the test.
pub struct Folder(PathBuf);

impl Folder {
    pub fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let unique = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("gafview-glb-{}-{unique}", std::process::id());
        let path = std::env::temp_dir().join(name);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn write(&self, name: &str, content: impl AsRef<[u8]>) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, content).unwrap();
        path
    }

    /// Leaves the folder in place.
    pub fn keep(self) -> PathBuf {
        let path = self.0.clone();
        std::mem::forget(self);
        path
    }

    /// A model of one triangle, `TRIANGLE`, as mesh 0 of the given nodes.
    /// The file claims to have `count` vertices; there are three.
    pub fn write_model(&self, name: &str, nodes: &str, count: usize) -> PathBuf {
        write_model(&self.0, name, nodes, count)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The numbers as a glTF buffer stores them.
pub fn bytes(values: &[f32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn write_model(folder: &Path, name: &str, nodes: &str, count: usize) -> PathBuf {
    std::fs::write(folder.join("t.bin"), bytes(&TRIANGLE)).unwrap();
    let path = folder.join(name);
    std::fs::write(
        &path,
        format!(
            r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],
                "nodes":[{nodes}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}}}}]}}],
                "accessors":[{{"bufferView":0,"componentType":5126,"count":{count},"type":"VEC3",
                  "min":[0,0,0],"max":[1,1,0]}}],
                "bufferViews":[{{"buffer":0,"byteLength":36}}],
                "buffers":[{{"uri":"t.bin","byteLength":36}}]}}"#
        ),
    )
    .unwrap();
    path
}
