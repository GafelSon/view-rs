//! Draws a model: on the CPU, or through a `Renderer` that does it elsewhere.
//!
//! On the CPU, only the part of the view that the model can cover gets a picture, and it is
//! drawn in strips so that one small depth buffer serves the whole of it.

pub mod blueprint;
mod canvas;
mod edge;
mod grid;
#[cfg(target_os = "macos")]
mod opengl;
mod picture;
pub(crate) mod projection;
pub mod raytrace;
mod spans;
mod surface;
mod triangle;
mod visible;

use std::sync::Arc;

use crate::models::{Camera, Model};
use canvas::Canvas;
pub use picture::{BACKGROUND, Picture};
use projection::Projection;
use visible::Visible;

const STRIP: usize = 64; // rows

/// Another way to draw what `render` draws.
pub trait Renderer {
    fn name(&self) -> &'static str;

    /// As `render`, keeping what it needs of the model until another is drawn.
    fn render(
        &mut self,
        model: &Arc<Model>,
        camera: Camera,
        size: [usize; 2],
        with_grid: bool,
    ) -> Result<Option<Picture>, String>;

    /// Frees what is kept of the model.
    fn release(&mut self);
}

/// The renderer on the graphics processor.
pub fn gpu() -> Result<Box<dyn Renderer>, String> {
    #[cfg(target_os = "macos")]
    return Ok(Box::new(opengl::OpenGl::new()?));
    #[cfg(not(target_os = "macos"))]
    Err("OpenGL drawing is only on macOS so far".into())
}

/// Draws the model as seen in a view of `width` x `height`, in perspective and
/// with a floor through it if `with_grid`. `None` if nothing shows.
pub fn render(
    model: &Model,
    camera: Camera,
    width: usize,
    height: usize,
    with_grid: bool,
) -> Option<Picture> {
    let projection = Projection::new(model, camera, [width, height], with_grid);
    let around = with_grid.then(|| grid::area(model, camera.zoom));
    let visible = Visible::find(model, &projection, [width, height], around.as_ref())?;
    let lines: Vec<_> = with_grid
        .then(|| {
            grid::lines(model, camera.zoom)
                .map(|(ends, color)| (ends.map(|p| projection.point(p)), color))
        })
        .into_iter()
        .flatten()
        .collect();
    let (columns, rows) = (&visible.columns, &visible.rows);

    let mut picture = Picture::new(columns, rows);
    let light = camera.light.shine();
    let mut depth = vec![0.0; picture.width * STRIP.min(picture.height)];
    let strips = picture.pixels.chunks_mut(picture.width * STRIP * 4);
    for (strip, top) in strips.zip(rows.clone().step_by(STRIP)) {
        let mut canvas = Canvas::new(columns.clone(), top, strip, &mut depth);
        for cluster in &visible.clusters {
            if cluster.rows.start >= canvas.rows.end || cluster.rows.end <= canvas.rows.start {
                continue;
            }
            let part = cluster.part;
            let texture = part.texture.filter(|_| !camera.plain);
            let texture = texture.map(|i| &model.textures[i]);
            for corners in cluster.triangles {
                let points = corners.map(|i| projection.point(part.points[i as usize]));
                canvas.draw(part, texture, *corners, points, projection.lens, &light);
            }
        }
        // After the model, so that it hides what is behind it.
        for &(ends, color) in &lines {
            canvas.line(ends, color);
        }
    }
    Some(picture)
}
