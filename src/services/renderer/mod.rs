//! Draws a model on the CPU.
//!
//! Only the part of the view that the model can cover gets a picture, and it is
//! drawn in strips so that one small depth buffer serves the whole of it.

mod canvas;
mod edge;
mod picture;
pub(crate) mod projection;
mod spans;
mod surface;
mod triangle;
mod visible;

use crate::models::{Camera, Model};
use canvas::Canvas;
pub use picture::{BACKGROUND, Picture};
use projection::Projection;
use visible::Visible;

const STRIP: usize = 64; // rows

/// Draws the model as seen in a view of `width` x `height`. `None` if nothing shows.
pub fn render(model: &Model, camera: Camera, width: usize, height: usize) -> Option<Picture> {
    let projection = Projection::new(model, camera, [width, height]);
    let visible = Visible::find(model, &projection, [width, height])?;
    let (columns, rows) = (&visible.columns, &visible.rows);

    let mut picture = Picture::new(columns, rows);
    let mut depth = vec![0.0; picture.width * STRIP.min(picture.height)];
    let strips = picture.pixels.chunks_mut(picture.width * STRIP * 4);
    for (strip, top) in strips.zip(rows.clone().step_by(STRIP)) {
        let mut canvas = Canvas::new(columns.clone(), top, strip, &mut depth);
        for cluster in &visible.clusters {
            if cluster.rows.start >= canvas.rows.end || cluster.rows.end <= canvas.rows.start {
                continue;
            }
            let part = cluster.part;
            let texture = part.texture.map(|i| &model.textures[i]);
            for corners in cluster.triangles {
                let points = corners.map(|i| projection.point(part.points[i as usize]));
                canvas.draw(part, texture, *corners, points);
            }
        }
    }
    Some(picture)
}
