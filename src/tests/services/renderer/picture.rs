use std::{
    collections::HashSet,
    sync::atomic::{AtomicBool, Ordering},
};

use gltf::texture::WrappingMode;

use super::{colors, drawn, model_of};
use crate::{
    models::{Camera, Model, Texture},
    services::renderer::{
        BACKGROUND, blueprint::blueprints, projection::Projection, raytrace::trace, render,
    },
};

const SIZE: usize = 200;

#[test]
fn cube_shows_three_differently_shaded_faces() {
    let picture = render(&Model::cube(), Camera::default(), SIZE, SIZE, false).unwrap();
    let shades: HashSet<&[u8; 4]> = colors(&picture)
        .iter()
        .filter(|p| **p != BACKGROUND)
        .collect();
    assert_eq!(shades.len(), 3);
}

#[test]
fn the_picture_is_clear_behind_the_model() {
    let picture = render(&Model::cube(), Camera::default(), SIZE, SIZE, false).unwrap();
    assert_eq!(
        &picture.pixels[..4],
        &[0; 4],
        "the canvas behind it shows through"
    );
}

#[test]
fn huge_and_tiny_models_stay_inside_the_picture_at_any_angle() {
    for factor in [1e-6, 1.0, 1e6] {
        let mut part = Model::cube().parts.remove(0);
        for p in &mut part.points {
            *p = p.map(|v| (v + 5.0) * factor);
        }
        let model = model_of(part);
        let mut camera = Camera::default();
        for _ in 0..24 {
            camera.rotate(31.0, 17.0);
            let [left, top, right, bottom] =
                drawn(&render(&model, camera, SIZE, SIZE, false).unwrap());
            assert!(left > 0 && top > 0 && right < SIZE - 1 && bottom < SIZE - 1);
            assert!((right - left).max(bottom - top) > SIZE / 2);
        }
    }
}

#[test]
fn the_picture_covers_only_the_model() {
    let mut camera = Camera::default();
    let picture = render(&Model::cube(), camera, 800, SIZE, false).unwrap();
    assert!(picture.width < SIZE + 2 && picture.left > 290);
    let [left, top, right, bottom] = drawn(&picture);
    // A pixel or two to spare on each side, and nothing cut off.
    assert!((1..4).contains(&(left - picture.left)) && (1..4).contains(&(top - picture.top)));
    assert!((1..4).contains(&(picture.left + picture.width - right)));
    assert!((1..4).contains(&(picture.top + picture.height - bottom)));

    // Zoomed in, the picture stays inside the view.
    camera.zoom(1e9);
    let picture = render(&Model::cube(), camera, 800, SIZE, false).unwrap();
    assert_eq!((picture.width, picture.height), (800, SIZE));
}

#[test]
fn the_floor_passes_through_the_model_and_around_it() {
    let plain = render(&Model::cube(), Camera::default(), SIZE, SIZE, false).unwrap();
    let with = render(&Model::cube(), Camera::default(), SIZE, SIZE, true).unwrap();
    assert!(with.width > plain.width, "it reaches past the model");
    // The red axis, and lines that let the canvas show through.
    assert!(colors(&with).contains(&[82, 54, 246, 255]));
    assert!(colors(&with).iter().any(|p| p[3] > 0 && p[3] < 255));
    // In front of the middle the blue cube is nearer than the floor, and hides it.
    let middle = (SIZE / 2 - with.top) * with.width + SIZE / 2 - with.left;
    let [blue, _, red, alpha] = colors(&with)[middle];
    assert!(alpha == 255 && blue > red);
}

#[test]
fn perspective_enlarges_what_is_near_and_can_be_undone() {
    let model = Model::cube();
    let flat = Projection::new(&model, Camera::default(), [SIZE; 2], false);
    let seen = Projection::new(&model, Camera::default(), [SIZE; 2], true);
    let lens = seen.lens.unwrap();
    for &p in &model.parts[0].points {
        let [a, b] = [flat.point(p), seen.point(p)];
        let back = lens.flat(b);
        let middle = SIZE as f32 / 2.0;
        assert!((back[0] - (a[0] - middle)).abs() < 0.01);
        assert!((back[1] - (a[1] - middle)).abs() < 0.01);
        assert!((back[2] - a[2]).abs() < 0.01);
        assert_eq!((b[0] - middle).abs() > (a[0] - middle).abs(), a[2] > 0.0);
    }
}

#[test]
fn zooming_out_leaves_the_floor_as_large() {
    let mut camera = Camera::default();
    let near = render(&Model::cube(), camera, SIZE, SIZE, true).unwrap();
    camera.zoom(-1e9);
    let far = render(&Model::cube(), camera, SIZE, SIZE, true).unwrap();
    assert!(far.width >= near.width && far.height >= near.height / 2);
    assert!(colors(&far).contains(&[82, 54, 246, 255]), "still a floor");
}

#[test]
fn hidden_textures_leave_the_plain_color() {
    let mut part = Model::cube().parts.remove(0);
    part.uvs = vec![[0.5, 0.5]; part.points.len()];
    part.texture = Some(0);
    let black = Texture::new([1, 1], vec![0, 0, 0], false, [WrappingMode::Repeat; 2]);
    let model = Model::new(vec![part], vec![black], None);
    let mut camera = Camera::default();
    let with = render(&model, camera, SIZE, SIZE, false).unwrap();
    camera.plain = true;
    let without = render(&model, camera, SIZE, SIZE, false).unwrap();
    assert!(colors(&with).iter().all(|p| p[..3] == [0; 3]));
    assert!(colors(&without).iter().any(|p| p[0] > 0));
}

#[test]
fn ray_tracing_shows_the_model_and_its_shadow() {
    let model = Model::cube();
    let stop = AtomicBool::new(false);
    let traced = trace(&model, Camera::default(), SIZE, SIZE, false, &stop).unwrap();
    let flat = render(&model, Camera::default(), SIZE, SIZE, false).unwrap();
    // The same pixels are the model in both.
    let solid = |p: &[u8; 4]| p[3] == 255;
    let covered = colors(&traced).iter().filter(|p| solid(p)).count();
    let drawn = colors(&flat).iter().filter(|p| solid(p)).count();
    assert!(covered.abs_diff(drawn) < drawn / 100, "{covered} {drawn}");
    let shadow = colors(&traced)
        .iter()
        .filter(|p| p[..3] == [0; 3] && p[3] > 0);
    assert!(shadow.count() > 100);

    stop.store(true, Ordering::Relaxed);
    assert!(trace(&model, Camera::default(), SIZE, SIZE, false, &stop).is_none());
}

#[test]
fn a_blueprint_has_the_outline_but_not_the_diagonals() {
    let [front] = blueprints(&Model::cube(), [[0.0, 0.0]], [SIZE; 2]);
    let ink = [255, 238, 222, 255];
    let at = |x: usize, y: usize| colors(&front)[y * SIZE + x];
    // A square: ink on its border, none across its face.
    let inked: Vec<_> = (0..SIZE * SIZE)
        .filter(|&i| colors(&front)[i] == ink)
        .map(|i| [i % SIZE, i / SIZE])
        .collect();
    let left = inked.iter().map(|p| p[0]).min().unwrap();
    let right = inked.iter().map(|p| p[0]).max().unwrap();
    assert!(right - left > SIZE / 3);
    for step in 5..(right - left - 5) {
        assert_ne!(at(left + step, left + step), ink, "no diagonal");
    }
}
