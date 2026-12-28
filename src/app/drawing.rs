//! Keeps the last picture of the model and puts it in the window.

use std::sync::{Arc, Weak};

use gpui::{Bounds, Corners, Pixels, RenderImage, Window, point, px, size};

use crate::{
    models::{Camera, Model},
    services::renderer::{Picture, render},
};

#[derive(Default)]
pub struct Drawing {
    /// The model and view size it was drawn for. Weak, so a closed model is freed.
    drawn: Option<(Weak<Model>, [usize; 2])>,
    /// The picture and its place in the view, in device pixels. `None` if
    /// nothing of the model was in view.
    picture: Option<(Bounds<f32>, Arc<RenderImage>)>,
    /// How many pictures were drawn.
    #[cfg(test)]
    pub(crate) count: usize,
}

impl Drawing {
    /// Draws again only if the model or the view size changed.
    pub fn paint(&mut self, model: &Arc<Model>, bounds: Bounds<Pixels>, window: &mut Window) {
        let scale = window.scale_factor();
        let size = [bounds.size.width, bounds.size.height];
        let size = size.map(|side| (f32::from(side) * scale) as usize);
        if size.contains(&0) {
            return;
        }
        if !self.drawn_for(model) || self.drawn.as_ref().is_some_and(|drawn| drawn.1 != size) {
            self.release(window); // first, so that the new picture can take its memory
            let picture = render(model, Camera::default(), size[0], size[1]);
            self.picture = picture.and_then(to_image);
            self.drawn = Some((Arc::downgrade(model), size));
            #[cfg(test)]
            {
                self.count += 1;
            }
        }
        self.show(bounds, scale, window);
    }

    /// Frees the picture unless it is of `model`.
    pub fn keep_only(&mut self, model: Option<&Arc<Model>>, window: &mut Window) {
        if !model.is_some_and(|model| self.drawn_for(model)) {
            self.release(window);
            self.drawn = None;
        }
    }

    fn drawn_for(&self, model: &Arc<Model>) -> bool {
        self.drawn
            .as_ref()
            .and_then(|(drawn, _)| drawn.upgrade())
            .is_some_and(|drawn| Arc::ptr_eq(&drawn, model))
    }

    #[cfg(test)]
    pub(crate) fn holds_picture(&self) -> bool {
        self.picture.is_some()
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
