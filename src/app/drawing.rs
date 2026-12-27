//! Keeps the last picture of the model and puts it in the window.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use gpui::{Bounds, Corners, Pixels, RenderImage, Window, point, px, size};

use crate::{
    models::{Camera, Model},
    services::renderer::{Picture, render},
};

#[derive(Default)]
pub struct Drawing {
    /// The view size and camera it was drawn for. `None` if it is out of date.
    view: Option<([usize; 2], Camera)>,
    /// The picture and its place in the view, in device pixels. `None` if
    /// nothing of the model was in view.
    picture: Option<(Bounds<f32>, Arc<RenderImage>)>,
    /// How long drawing took.
    pub time: Option<Duration>,
}

impl Drawing {
    /// To be called when the model changes.
    pub fn expire(&mut self) {
        self.view = None;
    }

    /// Draws again only if the view size, the camera or the model changed.
    pub fn paint(
        &mut self,
        model: &Model,
        camera: Camera,
        bounds: Bounds<Pixels>,
        window: &mut Window,
    ) {
        let scale = window.scale_factor();
        let size = [bounds.size.width, bounds.size.height];
        let size = size.map(|side| (f32::from(side) * scale) as usize);
        if size.contains(&0) {
            return;
        }
        if self.view != Some((size, camera)) {
            self.release(window); // first, so that the new picture can take its memory
            let started = Instant::now();
            let picture = render(model, camera, size[0], size[1]);
            self.time = Some(started.elapsed());
            self.view = Some((size, camera));
            self.picture = picture.and_then(to_image);
            window.request_animation_frame();
        }
        self.show(bounds, scale, window);
    }

    fn release(&mut self, window: &mut Window) {
        if let Some((_, old)) = self.picture.take()
            && let Err(error) = window.drop_image(old)
        {
            eprintln!("could not release the old picture: {error}");
        }
    }

    fn show(&self, bounds: Bounds<Pixels>, scale: f32, window: &mut Window) {
        let Some((place, image)) = &self.picture else {
            return;
        };
        let place = Bounds::new(
            bounds.origin + place.origin.map(|v| px(v / scale)),
            place.size.map(|v| px(v / scale)),
        );
        let corners = Corners::default();
        if let Err(error) = window.paint_image(place, place, corners, image.clone(), 0, false) {
            eprintln!("could not show the picture: {error}");
        }
    }
}

fn to_image(picture: Picture) -> Option<(Bounds<f32>, Arc<RenderImage>)> {
    let (width, height) = (picture.width, picture.height);
    let place = Bounds::new(
        point(picture.left as f32, picture.top as f32),
        size(width as f32, height as f32),
    );
    let buffer = image::RgbaImage::from_raw(width as u32, height as u32, picture.pixels)?;
    Some((
        place,
        Arc::new(RenderImage::new([image::Frame::new(buffer)])),
    ))
}
