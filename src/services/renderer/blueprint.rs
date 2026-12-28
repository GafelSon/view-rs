//! A technical drawing: the edges of the model that can be seen, in white on blue.

use std::collections::HashMap;

use super::{canvas::Canvas, picture::Picture, projection::Projection};
use crate::models::{Camera, Model, Vec3};

const PAPER: [u8; 4] = [107, 62, 24, 255]; // BGRA
const RULE: [u8; 4] = [122, 76, 36, 255];
const INK: [u8; 4] = [255, 238, 222, 255];
/// Faces that meet at more than about 30 degrees have an edge to draw.
const SHARP: f32 = 0.86;
const RULE_EVERY: usize = 32; // pixels

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Of length one. Zero for a triangle without area.
fn normal([a, b, c]: [Vec3; 3]) -> Vec3 {
    let u: Vec3 = std::array::from_fn(|i| b[i] - a[i]);
    let v: Vec3 = std::array::from_fn(|i| c[i] - a[i]);
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let length = dot(n, n).sqrt().max(f32::MIN_POSITIVE);
    n.map(|n| n / length)
}

struct Edge {
    ends: [Vec3; 2],
    /// Of the first two faces that share it.
    normals: [Vec3; 2],
    faces: u32,
}

/// Each edge once, however its corners are stored.
fn edges(model: &Model) -> Vec<Edge> {
    let mut found: HashMap<[[u32; 3]; 2], Edge> = HashMap::new();
    for part in &model.parts {
        for corners in &part.corners {
            let points = corners.map(|i| part.points[i as usize]);
            let normal = normal(points);
            for (from, to) in [(0, 1), (1, 2), (2, 0)] {
                let mut ends = [points[from], points[to]];
                let mut key = ends.map(|p| p.map(f32::to_bits));
                if key[1] < key[0] {
                    key.swap(0, 1);
                    ends.swap(0, 1);
                }
                let edge = found.entry(key).or_insert(Edge {
                    ends,
                    normals: [normal; 2],
                    faces: 0,
                });
                if edge.faces == 1 {
                    edge.normals[1] = normal;
                }
                edge.faces += 1;
            }
        }
    }
    found.into_values().collect()
}

/// Draws the model from each of the angles (yaw, pitch), `width` by `height` pixels.
pub fn blueprints<const N: usize>(
    model: &Model,
    angles: [[f32; 2]; N],
    [width, height]: [usize; 2],
) -> [Picture; N] {
    let edges = edges(model);
    angles.map(|[yaw, pitch]| {
        let mut camera = Camera::default();
        camera.look(yaw, pitch);
        let projection = Projection::new(model, camera, [width, height], false);
        let mut picture = Picture::new(&(0..width), &(0..height));
        let mut depth = vec![0.0; width * height];
        let mut canvas = Canvas::new(0..width, 0, &mut picture.pixels, &mut depth);

        // The faces only hide what is behind them.
        for part in &model.parts {
            for &corners in &part.corners {
                let points = corners.map(|i| projection.point(part.points[i as usize]));
                canvas.draw(part, None, corners, points, None, &camera.light.shine());
            }
        }
        canvas.paper(|x, y| {
            if x % RULE_EVERY == 0 || y % RULE_EVERY == 0 {
                RULE
            } else {
                PAPER
            }
        });

        let turn = camera.turn();
        // Lines lie on their own faces, so they are brought a little nearer.
        let nearer = model.radius * projection.scale * 0.01;
        for edge in &edges {
            let [a, b] = edge.normals.map(|n| turn(n)[2]);
            let outline = a * b <= 0.0;
            let sharp = dot(edge.normals[0], edge.normals[1]).abs() < SHARP;
            if edge.faces == 1 || sharp || outline {
                let ends = edge.ends.map(|p| {
                    let [x, y, z] = projection.point(p);
                    [x, y, z + nearer]
                });
                canvas.line(ends, INK);
            }
        }
        picture
    })
}
