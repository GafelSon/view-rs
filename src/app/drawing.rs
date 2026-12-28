//! Keeps the last picture of the model and puts it in the window.

use std::{
    collections::VecDeque,
    sync::{Arc, Weak},
    time::{Duration, Instant},
};

use gpui::{Bounds, ContentMask, Corners, Pixels, RenderImage, Window, point, px, size};

use crate::{
    models::{Camera, Model},
    services::renderer::{Picture, Renderer, render},
};

/// Draw times kept for the panel.
const HISTORY: usize = 32;

#[derive(Default)]
pub struct Drawing {
    /// The model, view size and angle it was drawn for. Weak, so a closed model is freed.
    drawn: Option<(Weak<Model>, [usize; 2], Camera)>,
    /// The picture and its place in the view, in device pixels. `None` if
    /// nothing of the model was in view.
    picture: Option<(Bounds<f32>, Arc<RenderImage>)>,
    /// Whether the grid planes are drawn too.
    grid: bool,
    /// Draws in place of the CPU, if set.
    gpu: Option<Box<dyn Renderer>>,
    /// The shorter side of the view, as last painted.
    pub(crate) side: f32,
    /// How long the last picture took to draw, and its bytes.
    pub(crate) last: Option<(Duration, u64)>,
    /// The seconds the latest pictures took, oldest first.
    pub(crate) times: VecDeque<f32>,
    /// How many pictures were drawn.
    #[cfg(test)]
    pub(crate) count: usize,
}

impl Drawing {
    /// Draws again only if the model, view size or camera changed. Gives the
    /// reason if the graphics processor failed, and the CPU took over.
    pub fn paint(
        &mut self,
        model: &Arc<Model>,
        camera: Camera,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        dragging: bool,
        turning: bool,
    ) -> Option<String> {
        let mut failed = None;
        let scale = window.scale_factor();
        self.side = f32::from(bounds.size.width.min(bounds.size.height));
        let size = [bounds.size.width, bounds.size.height];
        let size = size.map(|side| (f32::from(side) * scale) as usize);
        if size.contains(&0) {
            return None;
        }
        // Half the pixels while turning keeps the drag responsive; the full
        // picture is drawn once the button is released.
        let drawn_size = if turning {
            size.map(|side| (side / 2).max(1))
        } else {
            size
        };
        let same_model = self.drawn_for(model);
        let changed = !same_model
            || self
                .drawn
                .as_ref()
                .is_some_and(|(_, drawn, seen)| *drawn != drawn_size || *seen != camera);
        // While the edge is dragged the canvas changes every frame: stretch
        // the last picture, and draw it properly once when the drag ends.
        if changed && !(dragging && same_model) {
            self.release(window); // first, so that the new picture can take its memory
            let start = Instant::now();
            let drawn = self
                .gpu
                .as_mut()
                .map(|gpu| gpu.render(model, camera, drawn_size, self.grid));
            let picture = match drawn {
                Some(Ok(picture)) => picture,
                other => {
                    if let Some(Err(reason)) = other {
                        failed = Some(reason);
                        self.gpu = None;
                    }
                    render(model, camera, drawn_size[0], drawn_size[1], self.grid)
                }
            };
            let bytes = picture.as_ref().map_or(0, |p| p.pixels.len() as u64);
            let took = start.elapsed();
            self.last = Some((took, bytes));
            if self.times.len() == HISTORY {
                self.times.pop_front();
            }
            self.times.push_back(took.as_secs_f32());
            self.picture = picture.and_then(to_image);
            self.drawn = Some((Arc::downgrade(model), drawn_size, camera));
            #[cfg(test)]
            {
                self.count += 1;
            }
        }
        self.show(bounds, scale, size, window);
        failed
    }

    pub fn renderer(&self) -> &'static str {
        self.gpu.as_ref().map_or("CPU", |gpu| gpu.name())
    }

    pub fn set_gpu(&mut self, gpu: Option<Box<dyn Renderer>>) {
        self.gpu = gpu;
        self.drawn = None; // draw again
    }

    pub fn grid(&self) -> bool {
        self.grid
    }

    pub fn set_grid(&mut self, grid: bool) {
        if self.grid != grid {
            self.grid = grid;
            self.drawn = None; // draw again
        }
    }

    /// Frees the picture unless it is of `model`.
    pub fn keep_only(&mut self, model: Option<&Arc<Model>>, window: &mut Window) {
        if !model.is_some_and(|model| self.drawn_for(model)) {
            self.release(window);
            self.drawn = None;
            self.last = None;
            self.times.clear();
            if let Some(gpu) = &mut self.gpu {
                gpu.release();
            }
        }
    }

    fn drawn_for(&self, model: &Arc<Model>) -> bool {
        self.drawn
            .as_ref()
            .and_then(|(drawn, _, _)| drawn.upgrade())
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

    fn show(&self, bounds: Bounds<Pixels>, scale: f32, size: [usize; 2], window: &mut Window) {
        let Some((place, image)) = &self.picture else {
            return;
        };
        let drawn = self.drawn.as_ref().map_or(size, |(_, drawn, _)| *drawn);
        let place = stretched(*place, drawn, size);
        let place = Bounds::new(
            bounds.origin + place.origin.map(|v| px(v / scale)),
            place.size.map(|v| px(v / scale)),
        );
        let corners = Corners::default();
        // A stretched picture may be larger than the canvas has become.
        let inside = Some(ContentMask { bounds });
        window.with_content_mask(inside, |window| {
            if let Err(error) = window.paint_image(place, place, corners, image.clone(), 0, false) {
                eprintln!("could not show the picture: {error}");
            }
        });
    }
}

/// Where a picture drawn for `old` sits in a view of `now`: same fit, new size.
pub(crate) fn stretched(place: Bounds<f32>, old: [usize; 2], now: [usize; 2]) -> Bounds<f32> {
    if old == now {
        return place;
    }
    let ratio = now[0].min(now[1]) as f32 / old[0].min(old[1]).max(1) as f32;
    let from = old.map(|side| side as f32 / 2.0);
    let to = now.map(|side| side as f32 / 2.0);
    Bounds::new(
        point(
            to[0] + ratio * (place.origin.x - from[0]),
            to[1] + ratio * (place.origin.y - from[1]),
        ),
        size(place.size.width * ratio, place.size.height * ratio),
    )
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
