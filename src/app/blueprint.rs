//! The drawings of the model, for the panel to show.

use std::sync::{Arc, Weak};

use gpui::RenderImage;
use ui::prelude::*;

use super::Viewer;
use crate::{
    models::Model,
    services::renderer::{Picture, blueprint::blueprints},
};

/// Pixels along a side of each drawing on the card, and of its small one in the
/// picker.
const SIDE: usize = 560;
const SMALL: usize = 96;
/// The most pixels a side of the drawing in full screen gets.
const MOST: f32 = 2400.0;

/// Name, and the angles it is seen from: yaw, pitch.
pub(crate) const VIEWS: [(&str, [f32; 2]); 6] = [
    ("Front", [0.0, 0.0]),
    ("Right", [-90.0, 0.0]),
    ("Back", [180.0, 0.0]),
    ("Left", [90.0, 0.0]),
    ("Top", [0.0, 90.0]),
    ("Bottom", [0.0, -90.0]),
];

pub(crate) struct Drawings {
    /// Weak, so that a closed model is freed.
    of: Weak<Model>,
    pub images: Vec<Arc<RenderImage>>,
    pub small: Vec<Arc<RenderImage>>,
    /// The one shown in full screen: which view, its size, and the drawing.
    pub large: Option<(usize, [usize; 2], Arc<RenderImage>)>,
}

/// Each view of `VIEWS`, `side` pixels square.
fn all(model: &Model, side: usize) -> Vec<Arc<RenderImage>> {
    blueprints(model, VIEWS.map(|(_, angles)| angles), [side; 2])
        .into_iter()
        .filter_map(shown)
        .collect()
}

fn shown(picture: Picture) -> Option<Arc<RenderImage>> {
    let [width, height] = [picture.width as u32, picture.height as u32];
    let buffer = image::RgbaImage::from_raw(width, height, picture.pixels)?;
    Some(Arc::new(RenderImage::new([image::Frame::new(buffer)])))
}

fn release(images: impl IntoIterator<Item = Arc<RenderImage>>, window: &mut Window) {
    for image in images {
        if let Err(error) = window.drop_image(image) {
            eprintln!("could not release a drawing: {error}");
        }
    }
}

impl Viewer {
    /// Draws them when the model to show changes, and drops them when there is
    /// none to show.
    pub(crate) fn keep_blueprints(&mut self, window: &mut Window) {
        let model = self.current_model().filter(|_| self.blueprint).cloned();
        let kept = self.drawings.as_ref().and_then(|d| d.of.upgrade());
        if model.as_ref().map(Arc::as_ptr) != kept.as_ref().map(Arc::as_ptr) {
            let new = model.as_ref().map(|model| Drawings {
                of: Arc::downgrade(model),
                images: all(model, SIDE),
                small: all(model, SMALL),
                large: None,
            });
            if let Some(old) = std::mem::replace(&mut self.drawings, new) {
                release(old.images, window);
                release(old.small, window);
                release(old.large.map(|(_, _, image)| image), window);
            }
        }
        self.keep_large_blueprint(model.as_deref(), window);
    }

    /// Drawn at the size of the window, so that its lines stay sharp.
    fn keep_large_blueprint(&mut self, model: Option<&Model>, window: &mut Window) {
        let (Some(model), Some(drawings)) = (model, self.drawings.as_mut()) else {
            self.blueprint_full = false;
            return;
        };
        if !self.blueprint_full {
            release(drawings.large.take().map(|(_, _, image)| image), window);
            return;
        }
        let scale = window.scale_factor();
        let size = window.viewport_size();
        // What is left under the title bar and the bar of the page.
        let size = [size.width, size.height - px(90.)]
            .map(|side| (f32::from(side) * scale).clamp(1.0, MOST) as usize);
        let view = self.blueprint_view;
        if matches!(&drawings.large, Some((v, s, _)) if *v == view && *s == size) {
            return;
        }
        let [picture] = blueprints(model, [VIEWS[view].1], size);
        let new = shown(picture).map(|image| (view, size, image));
        let old = std::mem::replace(&mut drawings.large, new);
        release(old.map(|(_, _, image)| image), window);
    }
}
