use std::sync::Arc;

use gltf::texture::WrappingMode::{ClampToEdge, MirroredRepeat, Repeat};

use super::colors;
use crate::{
    models::{Camera, Model, Texture},
    services::renderer::{Picture, gpu, render},
};

const SIZE: usize = 300;

/// The share of pixels that are not nearly the same in both.
fn apart(a: &Picture, b: &Picture) -> f32 {
    assert_eq!((a.left, a.top, a.width), (b.left, b.top, b.width));
    let far = colors(a)
        .iter()
        .zip(colors(b))
        .filter(|(a, b)| (0..4).any(|i| a[i].abs_diff(b[i]) > 3));
    far.count() as f32 / colors(a).len() as f32
}

#[test]
fn opengl_draws_what_the_cpu_draws() {
    let mut gpu = gpu().unwrap();
    let model = Arc::new(Model::cube());
    let mut camera = Camera::default();
    for with_grid in [false, true] {
        for _ in 0..4 {
            camera.rotate(71.0, 23.0);
            let cpu = render(&model, camera, SIZE, SIZE, with_grid).unwrap();
            let other = gpu.render(&model, camera, [SIZE; 2], with_grid);
            let share = apart(&cpu, &other.unwrap().unwrap());
            // Edges may fall a pixel apart, and the floor is mostly edges.
            let allowed = if with_grid { 0.08 } else { 0.01 };
            assert!(share < allowed, "grid {with_grid}: {share}");
        }
    }
}

#[test]
fn packed_and_plain_textures_look_the_same_as_on_the_cpu() {
    let mut gpu = gpu().unwrap();
    // Large enough to be packed, and small enough to stay plain.
    for side in [301, 61] {
        for wrap in [ClampToEdge, Repeat, MirroredRepeat] {
            let pixels = (0..side * side)
                .flat_map(|i| {
                    let (x, y) = (i % side, i / side);
                    [
                        (x * 3) as u8,
                        (y * 5) as u8,
                        ((x / 7 + y / 9) % 2 * 200) as u8,
                    ]
                })
                .collect();
            let texture = Texture::new([side, side], pixels, false, [wrap; 2]);
            let mut part = Model::cube().parts.remove(0);
            part.uvs = part
                .points
                .iter()
                .map(|p| [p[0] + p[2], p[1] * 0.7])
                .collect();
            part.texture = Some(0);
            let model = Arc::new(Model::new(vec![part], vec![texture], None));
            let camera = Camera::default();
            let cpu = render(&model, camera, SIZE, SIZE, false).unwrap();
            let other = gpu.render(&model, camera, [SIZE; 2], false);
            // Where a sample falls between two texels, either may be taken.
            let share = apart(&cpu, &other.unwrap().unwrap());
            assert!(share < 0.04, "{side} {wrap:?}: {share}");
        }
    }
}

#[test]
fn a_changed_light_looks_the_same_on_both() {
    let mut gpu = gpu().unwrap();
    let model = Arc::new(Model::cube());
    let mut camera = Camera::default();
    let first = render(&model, camera, SIZE, SIZE, false).unwrap();
    camera.light.turn = 90;
    camera.light.strength = 120;
    let cpu = render(&model, camera, SIZE, SIZE, false).unwrap();
    assert!(apart(&first, &cpu) > 0.1, "the light made a difference");
    let other = gpu.render(&model, camera, [SIZE; 2], false);
    assert!(apart(&cpu, &other.unwrap().unwrap()) < 0.01);
}
