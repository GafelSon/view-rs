//! The drawings of the model, for the panel to show.

use std::sync::{Arc, Weak};

use gpui::RenderImage;
use ui::prelude::*;

use super::Viewer;
use crate::{models::Model, services::renderer::blueprint::blueprints};

/// Pixels along a side of each drawing.
const SIDE: usize = 560;

/// Name, and the angles it is seen from: yaw, pitch.
pub(crate) const VIEWS: [(&str, [f32; 2]); 3] = [
    ("Front", [0.0, 0.0]),
    ("Right", [-90.0, 0.0]),
    ("Top", [0.0, 90.0]),
];

pub(crate) struct Drawings {
    /// Weak, so that a closed model is freed.
    of: Weak<Model>,
    pub images: Vec<Arc<RenderImage>>,
}

impl Viewer {
    /// Draws them when the model to show changes, and drops them when there is
    /// none to show.
    pub(crate) fn keep_blueprints(&mut self, window: &mut Window) {
        let model = self.current_model().filter(|_| self.blueprint);
        let kept = self.drawings.as_ref().and_then(|d| d.of.upgrade());
        if model.map(Arc::as_ptr) == kept.as_ref().map(Arc::as_ptr) {
            return;
        }
        let new = model.map(|model| Drawings {
            of: Arc::downgrade(model),
            images: blueprints(model, VIEWS.map(|(_, angles)| angles), SIDE)
                .into_iter()
                .filter_map(|picture| {
                    let [width, height] = [picture.width as u32, picture.height as u32];
                    let buffer = image::RgbaImage::from_raw(width, height, picture.pixels)?;
                    Some(Arc::new(RenderImage::new([image::Frame::new(buffer)])))
                })
                .collect(),
        });
        if let Some(old) = std::mem::replace(&mut self.drawings, new) {
            for image in old.images {
                if let Err(error) = window.drop_image(image) {
                    eprintln!("could not release a drawing: {error}");
                }
            }
        }
    }
}
