use super::{colors, model_of};
use crate::{
    models::{Camera, Model, Part, Vec3},
    services::renderer::{BACKGROUND, projection::FILL, render},
};

const VIEW: [usize; 2] = [150, 130];

/// Tests every pixel of the view against every triangle, the slow and plain way.
#[test]
fn no_covered_pixel_is_left_out() {
    let model = random_triangles();
    let mut camera = Camera::default();
    for scroll in [0.0, 200.0, 300.0] {
        camera.zoom(scroll);
        camera.rotate(35.0, -25.0);
        let picture = render(&model, camera, VIEW[0], VIEW[1], false).unwrap();
        for corners in in_view(&model, camera) {
            for (x, y) in (0..VIEW[1]).flat_map(|y| (0..VIEW[0]).map(move |x| (x, y))) {
                if is_inside(corners, [x as f32 + 0.5, y as f32 + 0.5]) {
                    let at = (y - picture.top) * picture.width + x - picture.left;
                    assert_ne!(colors(&picture)[at], BACKGROUND, "{x}, {y}");
                }
            }
        }
    }
}

/// Some of them are long slivers, along either axis.
fn random_triangles() -> Model {
    let mut seed = 7u32;
    let mut random = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / (1u32 << 24) as f32 - 0.5
    };
    let stretch = [[1.0, 1.0, 1.0], [1.0, 1e-3, 1.0], [1e-3, 1.0, 1.0]];
    model_of(Part {
        corners: (0..300).map(|i| [i * 3, i * 3 + 1, i * 3 + 2]).collect(),
        points: (0..900)
            .map(|i| std::array::from_fn(|k| random() * stretch[i / 300][k]))
            .collect(),
        tint: [1.0; 3],
        ..Part::default()
    })
}

/// The corners of each triangle in the view, worked out apart from the renderer.
fn in_view(model: &Model, camera: Camera) -> Vec<[[f32; 2]; 3]> {
    let turn = camera.turn();
    let scale = VIEW[1] as f32 * FILL / (2.0 * model.radius) * camera.zoom;
    let place = |p: Vec3| {
        let p = turn(std::array::from_fn(|k| p[k] - model.center[k]));
        let [width, height] = VIEW.map(|side| side as f32);
        [p[0] * scale + width / 2.0, height / 2.0 - p[1] * scale]
    };
    let part = &model.parts[0];
    part.corners
        .iter()
        .map(|corners| corners.map(|i| place(part.points[i as usize])))
        .collect()
}

/// Pixels right on an edge may go either way, so they do not count.
fn is_inside([a, b, c]: [[f32; 2]; 3], p: [f32; 2]) -> bool {
    let side =
        |a: [f32; 2], b: [f32; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let sides = [side(a, b), side(b, c), side(c, a)];
    sides.iter().all(|s| *s > 0.01) || sides.iter().all(|s| *s < -0.01)
}
