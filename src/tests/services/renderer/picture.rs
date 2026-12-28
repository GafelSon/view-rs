use std::collections::HashSet;

use super::{colors, drawn, model_of};
use crate::{
    models::{Camera, Model},
    services::renderer::{BACKGROUND, render},
};

const SIZE: usize = 200;

#[test]
fn cube_shows_three_differently_shaded_faces() {
    let picture = render(&Model::cube(), Camera::default(), SIZE, SIZE).unwrap();
    let shades: HashSet<&[u8; 4]> = colors(&picture)
        .iter()
        .filter(|p| **p != BACKGROUND)
        .collect();
    assert_eq!(shades.len(), 3);
}

#[test]
fn the_picture_is_clear_behind_the_model() {
    let picture = render(&Model::cube(), Camera::default(), SIZE, SIZE).unwrap();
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
            let [left, top, right, bottom] = drawn(&render(&model, camera, SIZE, SIZE).unwrap());
            assert!(left > 0 && top > 0 && right < SIZE - 1 && bottom < SIZE - 1);
            assert!((right - left).max(bottom - top) > SIZE / 2);
        }
    }
}

#[test]
fn the_picture_covers_only_the_model() {
    let mut camera = Camera::default();
    let picture = render(&Model::cube(), camera, 800, SIZE).unwrap();
    assert!(picture.width < SIZE + 2 && picture.left > 290);
    let [left, top, right, bottom] = drawn(&picture);
    // A pixel or two to spare on each side, and nothing cut off.
    assert!((1..4).contains(&(left - picture.left)) && (1..4).contains(&(top - picture.top)));
    assert!((1..4).contains(&(picture.left + picture.width - right)));
    assert!((1..4).contains(&(picture.top + picture.height - bottom)));

    // Zoomed in, the picture stays inside the view.
    camera.zoom(1e9);
    let picture = render(&Model::cube(), camera, 800, SIZE).unwrap();
    assert_eq!((picture.width, picture.height), (800, SIZE));
}
