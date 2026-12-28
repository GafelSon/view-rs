//! Small copies of the model's textures, for the panel to show.

use std::sync::{Arc, Weak};

use gpui::RenderImage;
use ui::prelude::*;

use super::Viewer;
use crate::models::{Model, Texture};

/// The longer side of a small copy, in pixels.
const SIDE: usize = 128;

pub(crate) struct Thumbnails {
    /// Weak, so that a closed model is freed.
    of: Weak<Model>,
    pub images: Vec<Arc<RenderImage>>,
}

fn thumbnail(texture: &Texture) -> Option<Arc<RenderImage>> {
    let [width, height] = texture.size();
    let longer = width.max(height).max(1);
    let size = [width, height].map(|side| (side * SIDE.min(longer) / longer).max(1));
    let pixels = (0..size[1])
        .flat_map(|y| (0..size[0]).map(move |x| (x, y)))
        .flat_map(|(x, y)| {
            let [r, g, b] = texture.texel(x * width / size[0], y * height / size[1]);
            [b, g, r, 255]
        })
        .collect();
    let buffer = image::RgbaImage::from_raw(size[0] as u32, size[1] as u32, pixels)?;
    Some(Arc::new(RenderImage::new([image::Frame::new(buffer)])))
}

impl Viewer {
    /// Makes the small copies when the model to show changes, and drops them
    /// when there is none to show.
    pub(crate) fn keep_thumbnails(&mut self, window: &mut Window) {
        let model = self.current_model().filter(|_| self.textures);
        let kept = self.thumbnails.as_ref().and_then(|t| t.of.upgrade());
        if model.map(Arc::as_ptr) == kept.as_ref().map(Arc::as_ptr) {
            return;
        }
        let new = model.map(|model| Thumbnails {
            of: Arc::downgrade(model),
            images: model.textures.iter().filter_map(thumbnail).collect(),
        });
        if let Some(old) = std::mem::replace(&mut self.thumbnails, new) {
            for image in old.images {
                if let Err(error) = window.drop_image(image) {
                    eprintln!("could not release a small texture: {error}");
                }
            }
        }
    }
}
