mod scene;

use std::{path::Path, sync::Arc};

use gpui::{
    App, Bounds, Context, Corners, Pixels, RenderImage, Window, WindowBounds, WindowOptions,
    canvas, div, prelude::*, px, rgb, size,
};
use gpui_platform::application;

struct Viewer {
    model: Result<Arc<Vec<scene::Triangle>>, String>,
    /// The last picture and its size in device pixels.
    picture: Option<((usize, usize), Arc<RenderImage>)>,
}

impl Viewer {
    /// Redraws only when the window size changes.
    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window) {
        let Ok(model) = &self.model else { return };
        let scale = window.scale_factor();
        let width = (f32::from(bounds.size.width) * scale) as usize;
        let height = (f32::from(bounds.size.height) * scale) as usize;
        if width == 0 || height == 0 {
            return;
        }

        if self.picture.as_ref().map(|p| p.0) != Some((width, height)) {
            let pixels = scene::render(model, width, height);
            let Some(buffer) = image::RgbaImage::from_raw(width as u32, height as u32, pixels)
            else {
                return;
            };
            let next = Arc::new(RenderImage::new([image::Frame::new(buffer)]));
            if let Some((_, old)) = self.picture.replace(((width, height), next))
                && let Err(error) = window.drop_image(old)
            {
                eprintln!("could not release the old picture: {error}");
            }
        }

        let Some((_, picture)) = &self.picture else {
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
                root.child(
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
    let model = model.map(Arc::new);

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
        cx.open_window(options, |_, cx| {
            cx.new(|_| Viewer {
                model,
                picture: None,
            })
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
