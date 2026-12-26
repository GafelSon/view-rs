mod scene;
mod usage;

use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

use gpui::{
    App, Bounds, Context, Corners, ExternalPaths, FocusHandle, KeyDownEvent, MouseButton,
    MouseDownEvent, MouseMoveEvent, PathPromptOptions, Pixels, Point, RenderImage, ScrollEvent,
    Task, Window, WindowBounds, WindowOptions, canvas, div, prelude::*, px, rgb, size,
};
use gpui_platform::application;

type Picture = (
    (usize, usize),
    scene::Camera,
    Arc<scene::Model>,
    Arc<RenderImage>,
);

struct Viewer {
    model: Option<Arc<scene::Model>>,
    name: String,
    /// Why the last file could not be opened.
    error: Option<String>,
    /// Replacing a task cancels it, so the latest file wins.
    loading: Option<Task<()>>,
    dialog: Option<Task<()>>,
    camera: scene::Camera,
    /// Where the pointer was during a drag.
    drag_from: Option<Point<Pixels>>,
    focus: FocusHandle,
    /// The last picture, with what it was drawn from.
    picture: Option<Picture>,
    /// Processor and memory use, once a first second has passed.
    usage: Option<String>,
    draw_time: Option<Duration>,
    _monitor: Task<()>,
}

impl Viewer {
    /// Shows the file at `path`, or a cube without one.
    fn new(path: Option<PathBuf>, cx: &mut Context<Self>) -> Self {
        let mut viewer = Self {
            model: None,
            name: String::new(),
            error: None,
            loading: None,
            dialog: None,
            camera: scene::Camera::default(),
            drag_from: None,
            focus: cx.focus_handle(),
            picture: None,
            usage: None,
            draw_time: None,
            _monitor: usage::watch(cx, |viewer: &mut Self, usage, cx| {
                viewer.usage = Some(usage);
                cx.notify();
            }),
        };
        match path {
            Some(path) => viewer.open(path, cx),
            None => {
                viewer.model = Some(Arc::new(scene::Model::new(scene::cube())));
                viewer.name = "Cube".into();
            }
        }
        viewer
    }

    /// Loads off the UI thread. The current model stays until the new one is ready.
    fn open(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.error = None;
        self.loading = Some(cx.spawn(async move |viewer, cx| {
            let source = path.clone();
            let loaded = cx
                .background_spawn(async move { scene::load(&source).map(scene::Model::new) })
                .await;
            // Fails only if the window is already gone.
            let _ = viewer.update(cx, |viewer, cx| viewer.loaded(&path, loaded, cx));
        }));
        cx.notify();
    }

    fn loaded(
        &mut self,
        path: &Path,
        loaded: Result<scene::Model, String>,
        cx: &mut Context<Self>,
    ) {
        self.loading = None;
        match loaded {
            Ok(model) => {
                self.error = model.warning.clone();
                self.model = Some(Arc::new(model));
                self.name = path
                    .file_name()
                    .unwrap_or(path.as_os_str())
                    .to_string_lossy()
                    .into_owned();
                self.camera = scene::Camera::default();
            }
            Err(reason) => {
                self.error = Some(format!("Could not load {}: {reason}", path.display()));
            }
        }
        cx.notify();
    }

    fn choose_file(&mut self, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        self.dialog = Some(cx.spawn(async move |viewer, cx| {
            let chosen = match answer.await {
                Ok(Ok(Some(paths))) => Ok(paths.into_iter().next()),
                Ok(Err(error)) => Err(format!("Could not show the file dialog: {error}")),
                // Cancelled.
                Ok(Ok(None)) | Err(_) => Ok(None),
            };
            // Fails only if the window is already gone.
            let _ = viewer.update(cx, |viewer, cx| match chosen {
                Ok(Some(path)) => viewer.open(path, cx),
                Ok(None) => {}
                Err(reason) => {
                    viewer.error = Some(reason);
                    cx.notify();
                }
            });
        }));
    }

    /// Opens the first glTF file dropped, or else the first file so its problem is shown.
    fn drop_files(&mut self, files: &ExternalPaths, _: &mut Window, cx: &mut Context<Self>) {
        let is_model = |path: &&PathBuf| {
            path.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("glb") || e.eq_ignore_ascii_case("gltf"))
        };
        let paths = files.paths();
        if let Some(path) = paths.iter().find(is_model).or(paths.first()) {
            self.open(path.clone(), cx);
        }
    }

    fn mouse_down(&mut self, event: &MouseDownEvent, _: &mut Window, _: &mut Context<Self>) {
        self.drag_from = Some(event.position);
    }

    fn mouse_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        // The button may have been released outside the window.
        if event.pressed_button != Some(MouseButton::Left) {
            self.drag_from = None;
            return;
        }
        if let Some(from) = self.drag_from.replace(event.position) {
            let moved = event.position - from;
            self.camera.rotate(f32::from(moved.x), f32::from(moved.y));
            cx.notify();
        }
    }

    fn scroll(&mut self, event: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        let moved = event.delta.pixel_delta(window.line_height());
        self.camera.zoom(f32::from(moved.y));
        cx.notify();
    }

    fn key_down(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let held = event.keystroke.modifiers;
        match event.keystroke.key.as_str() {
            "f" if !held.modified() => {
                self.camera = scene::Camera::default();
                cx.notify();
            }
            "o" if held.platform || held.control => self.choose_file(cx),
            _ => {}
        }
    }

    fn status_line(&self) -> String {
        let usage = self.usage.as_deref().unwrap_or("Measuring…");
        match self.draw_time {
            Some(time) => format!("{usage}  ·  Draw {:.1} ms", time.as_secs_f64() * 1000.0),
            None => usage.to_string(),
        }
    }

    /// Redraws only when the view size, the camera or the model changes.
    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window) {
        let Some(model) = &self.model else {
            return;
        };
        let scale = window.scale_factor();
        let width = (f32::from(bounds.size.width) * scale) as usize;
        let height = (f32::from(bounds.size.height) * scale) as usize;
        if width == 0 || height == 0 {
            return;
        }

        let size = (width, height);
        let current = self.picture.as_ref().is_some_and(|(s, camera, drawn, _)| {
            *s == size && *camera == self.camera && Arc::ptr_eq(drawn, model)
        });
        if !current {
            let started = Instant::now();
            let pixels = scene::render(model, self.camera, width, height);
            self.draw_time = Some(started.elapsed());
            let Some(buffer) = image::RgbaImage::from_raw(width as u32, height as u32, pixels)
            else {
                return;
            };
            let next = Arc::new(RenderImage::new([image::Frame::new(buffer)]));
            let next = (size, self.camera, model.clone(), next);
            if let Some((.., old)) = self.picture.replace(next)
                && let Err(error) = window.drop_image(old)
            {
                eprintln!("could not release the old picture: {error}");
            }
            window.request_animation_frame();
        }

        let Some((.., picture)) = &self.picture else {
            return;
        };
        if let Err(error) = window.paint_image(
            bounds,
            bounds,
            Corners::default(),
            picture.clone(),
            0,
            false,
        ) {
            eprintln!("could not show the picture: {error}");
        }
    }
}

impl Render for Viewer {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let [b, g, r, _] = scene::BACKGROUND;
        let viewer = cx.entity();
        let status = match &self.loading {
            Some(_) => "Loading…".to_string(),
            None => self.name.clone(),
        };

        let toolbar = div()
            .flex()
            .items_center()
            .gap_3()
            .p_2()
            .child(
                div()
                    .id("open")
                    .px_3()
                    .py_1()
                    .rounded_md()
                    .bg(rgb(0x3a3f47))
                    .hover(|style| style.bg(rgb(0x4a515c)))
                    .cursor_pointer()
                    .child("Open")
                    .on_click(cx.listener(|viewer, _, _, cx| viewer.choose_file(cx))),
            )
            .child(status);

        let view = div()
            .flex_1()
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_scroll(cx.listener(Self::scroll))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, cx| {
                        viewer.update(cx, |viewer, _| viewer.paint(bounds, window))
                    },
                )
                .size_full(),
            );

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(u32::from_be_bytes([0, r, g, b])))
            .text_color(rgb(0xe0e0e0))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .on_drop(cx.listener(Self::drop_files))
            .child(toolbar)
            .children(
                self.error
                    .clone()
                    .map(|reason| div().px_2().text_color(rgb(0xff8080)).child(reason)),
            )
            .child(view)
            .child(div().px_2().py_1().text_sm().child(self.status_line()))
    }
}

fn main() {
    let path = std::env::args_os().nth(1).map(PathBuf::from);

    application().run(move |cx: &mut App| {
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(900.0), px(700.0)),
                cx,
            ))),
            ..Default::default()
        };
        cx.open_window(options, |window, cx| {
            let viewer = cx.new(|cx| Viewer::new(path, cx));
            viewer.read(cx).focus.clone().focus(window, cx);
            viewer
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{FileDropEvent, Modifiers, ScrollDelta, TestAppContext, VisualTestContext, point};

    fn show_cube(cx: &mut TestAppContext) -> (gpui::Entity<Viewer>, &mut VisualTestContext) {
        cx.add_window_view(|window, cx| {
            let viewer = Viewer::new(None, cx);
            viewer.focus.focus(window, cx);
            viewer
        })
    }

    /// A folder holding a one-triangle model and a file that is not a model.
    fn sample_files() -> (PathBuf, PathBuf, PathBuf) {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let unique = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("view-rs-ui-{}-{unique}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let data: Vec<u8> = [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        std::fs::write(dir.join("t.bin"), data).unwrap();
        let model = dir.join("triangle.gltf");
        std::fs::write(
            &model,
            r#"{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],
            "nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],
            "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}],
            "bufferViews":[{"buffer":0,"byteLength":36}],
            "buffers":[{"uri":"t.bin","byteLength":36}]}"#,
        )
        .unwrap();
        let other = dir.join("notes.txt");
        std::fs::write(&other, "not a model").unwrap();
        (dir, model, other)
    }

    fn drop_on_window(cx: &mut VisualTestContext, paths: &[&PathBuf]) {
        let position = point(px(200.0), px(200.0));
        cx.simulate_event(FileDropEvent::Entered {
            position,
            paths: ExternalPaths(paths.iter().map(|p| (*p).clone()).collect()),
        });
        cx.simulate_event(FileDropEvent::Submit { position });
    }

    #[gpui::test]
    fn dropped_files_open_and_bad_ones_keep_the_model(cx: &mut TestAppContext) {
        let (dir, model, other) = sample_files();
        let (viewer, cx) = show_cube(cx);
        viewer.update(cx, |v, _| v.camera.rotate(30.0, 0.0));

        // The model is picked out from among other files.
        drop_on_window(cx, &[&other, &model]);
        viewer.read_with(cx, |v, _| {
            assert_eq!(v.name, "triangle.gltf");
            assert_eq!(v.camera, scene::Camera::default());
            assert!(v.error.is_none() && v.loading.is_none());
        });

        let shown = viewer.read_with(cx, |v, _| v.model.clone().unwrap());
        drop_on_window(cx, &[&other]);
        viewer.read_with(cx, |v, _| {
            assert!(v.error.as_ref().unwrap().contains("notes.txt"));
            assert!(Arc::ptr_eq(v.model.as_ref().unwrap(), &shown));
            assert_eq!(v.name, "triangle.gltf");
        });
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[gpui::test]
    fn the_button_and_shortcut_open_the_chosen_file(cx: &mut TestAppContext) {
        let (dir, model, _) = sample_files();
        let (viewer, cx) = show_cube(cx);
        let name = |cx: &mut VisualTestContext| viewer.read_with(cx, |v, _| v.name.clone());

        // The button sits in the top left corner.
        cx.simulate_click(point(px(24.0), px(20.0)), Modifiers::default());
        assert!(cx.did_prompt_for_paths());
        cx.simulate_path_prompt_response(|_| None);
        cx.run_until_parked();
        assert_eq!(name(cx), "Cube");

        cx.simulate_keystrokes("cmd-o");
        cx.simulate_path_prompt_response(|_| Some(vec![model.clone()]));
        cx.run_until_parked();
        assert_eq!(name(cx), "triangle.gltf");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[gpui::test]
    fn the_status_line_fills_in_after_a_second(cx: &mut TestAppContext) {
        let (viewer, cx) = show_cube(cx);
        let line = |cx: &mut VisualTestContext| viewer.read_with(cx, |v, _| v.status_line());
        assert!(line(cx).starts_with("Measuring"));

        cx.executor().advance_clock(Duration::from_secs(1));
        cx.run_until_parked();
        let line = line(cx);
        assert!(
            line.starts_with("This app: CPU ") && line.contains("Memory "),
            "{line}"
        );
    }

    #[gpui::test]
    fn mouse_and_keys_move_the_camera(cx: &mut TestAppContext) {
        let (viewer, cx) = show_cube(cx);
        let start = scene::Camera::default();
        let camera = |cx: &mut gpui::VisualTestContext| viewer.read_with(cx, |v, _| v.camera);
        let none = Modifiers::default();
        let at = |x: f32, y: f32| point(px(x), px(y));

        // Moving without the button does nothing.
        cx.simulate_mouse_move(at(50.0, 100.0), None, none);
        assert_eq!(camera(cx), start);

        cx.simulate_mouse_down(at(50.0, 100.0), MouseButton::Left, none);
        cx.simulate_mouse_move(at(90.0, 110.0), MouseButton::Left, none);
        let mut turned = start;
        turned.rotate(40.0, 10.0);
        assert_eq!(camera(cx), turned);

        cx.simulate_event(ScrollEvent {
            position: at(90.0, 110.0),
            delta: ScrollDelta::Pixels(at(0.0, 80.0)),
            ..Default::default()
        });
        let mut zoomed = turned;
        zoomed.zoom(80.0);
        assert_eq!(camera(cx), zoomed);

        cx.simulate_keystrokes("f");
        assert_eq!(camera(cx), start);
    }
}
