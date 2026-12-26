mod scene;

use std::{path::Path, sync::Arc};

use gpui::{
    App, Bounds, Context, Corners, FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseMoveEvent, Pixels, Point, RenderImage, ScrollEvent, Window, WindowBounds, WindowOptions,
    canvas, div, prelude::*, px, rgb, size,
};
use gpui_platform::application;

type Picture = ((usize, usize), scene::Camera, Arc<RenderImage>);

struct Viewer {
    model: Result<Arc<scene::Model>, String>,
    camera: scene::Camera,
    /// Where the pointer was during a drag.
    drag_from: Option<Point<Pixels>>,
    focus: FocusHandle,
    /// The last picture, with the size and camera it was drawn for.
    picture: Option<Picture>,
}

impl Viewer {
    fn new(model: Result<Arc<scene::Model>, String>, cx: &mut Context<Self>) -> Self {
        Self {
            model,
            camera: scene::Camera::default(),
            drag_from: None,
            focus: cx.focus_handle(),
            picture: None,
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
        if event.keystroke.key == "f" && !event.keystroke.modifiers.modified() {
            self.camera = scene::Camera::default();
            cx.notify();
        }
    }

    /// Redraws only when the window size or the camera changes.
    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window) {
        let Ok(model) = &self.model else { return };
        let scale = window.scale_factor();
        let width = (f32::from(bounds.size.width) * scale) as usize;
        let height = (f32::from(bounds.size.height) * scale) as usize;
        if width == 0 || height == 0 {
            return;
        }

        let wanted = ((width, height), self.camera);
        if self.picture.as_ref().map(|p| (p.0, p.1)) != Some(wanted) {
            let pixels = scene::render(model, self.camera, width, height);
            let Some(buffer) = image::RgbaImage::from_raw(width as u32, height as u32, pixels)
            else {
                return;
            };
            let next = Arc::new(RenderImage::new([image::Frame::new(buffer)]));
            if let Some((_, _, old)) = self.picture.replace((wanted.0, wanted.1, next))
                && let Err(error) = window.drop_image(old)
            {
                eprintln!("could not release the old picture: {error}");
            }
        }

        let Some((_, _, picture)) = &self.picture else {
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
        let root = div().size_full().bg(rgb(u32::from_be_bytes([0, r, g, b])));

        match &self.model {
            Err(reason) => root
                .flex()
                .items_center()
                .justify_center()
                .p_8()
                .text_color(rgb(0xff8080))
                .child(reason.clone()),
            Ok(_) => {
                let viewer = cx.entity();
                root.track_focus(&self.focus)
                    .on_key_down(cx.listener(Self::key_down))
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
                    )
            }
        }
    }
}

fn main() {
    let model = match std::env::args_os().nth(1) {
        None => Ok(scene::cube()),
        Some(path) => {
            let path = Path::new(&path);
            scene::load(path).map_err(|e| format!("Could not load {}: {e}", path.display()))
        }
    };
    let model = model.map(|triangles| Arc::new(scene::Model::new(triangles)));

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
            let viewer = cx.new(|cx| Viewer::new(model, cx));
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
    use gpui::{Modifiers, ScrollDelta, TestAppContext, point};

    #[gpui::test]
    fn mouse_and_keys_move_the_camera(cx: &mut TestAppContext) {
        let model = Ok(Arc::new(scene::Model::new(scene::cube())));
        let (viewer, cx) = cx.add_window_view(|window, cx| {
            let viewer = Viewer::new(model, cx);
            viewer.focus.focus(window, cx);
            viewer
        });
        let start = scene::Camera::default();
        let camera = |cx: &mut gpui::VisualTestContext| viewer.read_with(cx, |v, _| v.camera);
        let none = Modifiers::default();
        let at = |x: f32, y: f32| point(px(x), px(y));

        // Moving without the button does nothing.
        cx.simulate_mouse_move(at(50.0, 50.0), None, none);
        assert_eq!(camera(cx), start);

        cx.simulate_mouse_down(at(50.0, 50.0), MouseButton::Left, none);
        cx.simulate_mouse_move(at(90.0, 60.0), MouseButton::Left, none);
        let mut turned = start;
        turned.rotate(40.0, 10.0);
        assert_eq!(camera(cx), turned);

        cx.simulate_event(ScrollEvent {
            position: at(90.0, 60.0),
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
