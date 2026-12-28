mod coverage;
#[cfg(target_os = "macos")]
mod opengl;
mod picture;

use crate::{
    models::{Model, Part},
    services::renderer::{BACKGROUND, Picture},
};

fn colors(picture: &Picture) -> &[[u8; 4]] {
    picture.pixels.as_chunks().0
}

/// Bounding box, in the view, of everything that is not background: [left, top, right, bottom].
fn drawn(picture: &Picture) -> [usize; 4] {
    let mut b = [usize::MAX, usize::MAX, 0, 0];
    for (i, p) in colors(picture).iter().enumerate() {
        if *p != BACKGROUND {
            let x = picture.left + i % picture.width;
            let y = picture.top + i / picture.width;
            b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
        }
    }
    b
}

fn model_of(part: Part) -> Model {
    Model::new(vec![part], Vec::new(), None)
}
