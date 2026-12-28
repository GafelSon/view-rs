//! A floor through the middle of the model, as Blender draws one: it fades out
//! with distance, and its two middle lines are colored.

use crate::models::{Box3, Model, Vec3};

/// From the middle to an edge, in model radii. The diagonal must stay shorter
/// than the eye's distance, or a corner would be behind the eye.
const REACH: f32 = 3.0;
const CELL: f32 = 0.25; // in model radii, when not zoomed out
const MAJOR: usize = 4; // every so many lines is a stronger one
const PIECES: usize = 12; // of a line, each with its own strength

// BGRA; shows on light and dark.
const GRAY: [u8; 3] = [128, 128, 128];
const RED: [u8; 3] = [82, 54, 246]; // the x axis
const GREEN: [u8; 3] = [27, 164, 111]; // the z axis, which Blender calls y

/// How far the floor reaches. Zooming out widens it, so that it stays as large
/// in the view.
fn reach(model: &Model, zoom: f32) -> f32 {
    model.radius * REACH / zoom.min(1.0)
}

/// The box around the floor.
pub(crate) fn area(model: &Model, zoom: f32) -> Box3 {
    let reach = reach(model, zoom);
    Box3 {
        center: model.center,
        half: [reach, 0.0, reach],
    }
}

/// The floor's lines in pieces, with the color of each.
pub(crate) fn lines(model: &Model, zoom: f32) -> impl Iterator<Item = ([Vec3; 2], [u8; 4])> {
    let (center, reach) = (model.center, reach(model, zoom));
    // Zooming out doubles the cells before the lines crowd together.
    let cell = model.radius * CELL * (1.0 / zoom.min(1.0)).log2().floor().exp2();
    let count = (reach / cell) as isize; // on each side of the middle
    // Lines along x, then lines along z.
    [(0, 2, RED), (2, 0, GREEN)]
        .into_iter()
        .flat_map(move |(along, across, axis)| {
            (-count..=count).flat_map(move |i| {
                let at = i as f32 * cell / reach; // -1 to 1
                let (color, strength) = if i == 0 {
                    (axis, 255.0)
                } else if i % MAJOR as isize == 0 {
                    (GRAY, 150.0)
                } else {
                    (GRAY, 80.0)
                };
                (0..PIECES).filter_map(move |piece| {
                    let end = |n: usize| 2.0 * n as f32 / PIECES as f32 - 1.0;
                    let away = at.hypot((end(piece) + end(piece + 1)) / 2.0);
                    // Full up to 0.4 of the way out, gone at the edge.
                    let alpha = (strength * ((1.0 - away) / 0.6).min(1.0)) as u8;
                    let ends = [piece, piece + 1].map(|n| {
                        let mut point = center;
                        point[along] += end(n) * reach;
                        point[across] += at * reach;
                        point
                    });
                    let [b, g, r] = color;
                    (away < 1.0 && alpha > 0).then_some((ends, [b, g, r, alpha]))
                })
            })
        })
}
