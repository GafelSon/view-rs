//! A still picture made by following rays: soft shadows, darkened corners and a
//! shadow on the floor under the model. It draws what `render` draws otherwise,
//! from the same place, in the same light.

mod bvh;

use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

use self::bvh::{Bvh, Face, cross, dot, sub};
use super::{Picture, projection::Projection, surface::Surface};
use crate::models::{Camera, Model, Vec3};

/// Rays towards the light, and around each point, for every pixel.
const SHADOW_RAYS: u32 = 8;
const AROUND_RAYS: u32 = 8;
/// How wide the light is, which softens the edges of shadows.
const SPREAD: f32 = 0.08;
const FLOOR_DARKNESS: f32 = 140.0; // of 255, in full shadow
const BAND: usize = 8; // rows

fn unit(v: Vec3) -> Vec3 {
    let length = dot(v, v).sqrt().max(f32::MIN_POSITIVE);
    v.map(|v| v / length)
}

fn along(from: Vec3, way: Vec3, far: f32) -> Vec3 {
    std::array::from_fn(|i| from[i] + way[i] * far)
}

/// Numbers that look random but are the same every time.
struct Random(u32);

impl Random {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }

    /// A point in the ball of radius one.
    fn ball(&mut self) -> Vec3 {
        loop {
            let p: Vec3 = std::array::from_fn(|_| 2.0 * self.next() - 1.0);
            if dot(p, p) <= 1.0 {
                return p;
            }
        }
    }
}

struct Scene<'a> {
    model: &'a Model,
    camera: Camera,
    bvh: Bvh,
    towards: Vec3,
    strength: f32,
    ambient: f32,
    /// The model's radius in pixels.
    radius: f32,
    /// A point of the floor under the model, and the way up from it.
    floor: (Vec3, Vec3),
}

impl Scene<'_> {
    /// The share of the light that gets to `point`.
    fn lit(&self, point: Vec3, random: &mut Random) -> f32 {
        let reached = (0..SHADOW_RAYS)
            .filter(|_| {
                let way = unit(along(self.towards, random.ball(), SPREAD));
                self.bvh.hit(point, way, f32::MAX, true).is_none()
            })
            .count();
        reached as f32 / SHADOW_RAYS as f32
    }

    /// The share of its surroundings that `point` can see.
    fn open(&self, point: Vec3, normal: Vec3, random: &mut Random) -> f32 {
        let reached = (0..AROUND_RAYS)
            .filter(|_| {
                let way = unit(along(normal, unit(random.ball()), 0.99));
                self.bvh.hit(point, way, self.radius * 0.4, true).is_none()
            })
            .count();
        reached as f32 / AROUND_RAYS as f32
    }

    /// BGRA of what the ray from `from` sees.
    fn color(&self, from: Vec3, way: Vec3, random: &mut Random) -> [u8; 4] {
        let Some(hit) = self.bvh.hit(from, way, f32::MAX, false) else {
            return self.on_floor(from, way, random);
        };
        let face = &self.bvh.faces[hit.face];
        let mut normal = unit(cross(face.u, face.v));
        if dot(normal, way) > 0.0 {
            normal = normal.map(|n| -n); // both sides are lit
        }
        // A little off the face, or the rays would hit it where they start.
        let point = along(along(from, way, hit.far), normal, self.radius * 1e-4);
        let facing = dot(normal, self.towards).max(0.0);
        let light = if facing > 0.0 {
            facing * self.lit(point, random)
        } else {
            0.0
        };
        let around = 0.35 + 0.65 * self.open(point, normal, random);
        let shade = self.ambient * around + self.strength * light;

        let part = &self.model.parts[face.part as usize];
        let texture = part.texture.filter(|_| !self.camera.plain);
        let texture = texture.map(|i| &self.model.textures[i]);
        let corners = part.corners[face.triangle as usize];
        Surface::new(part, texture, corners, shade).color(hit.weights)
    }

    /// Clear but for the model's shadow.
    fn on_floor(&self, from: Vec3, way: Vec3, random: &mut Random) -> [u8; 4] {
        let (center, up) = self.floor;
        let fall = dot(way, up);
        if fall >= 0.0 {
            return [0; 4]; // seen from below, or never met
        }
        let far = dot(sub(center, from), up) / fall;
        let point = along(from, way, far);
        let off = sub(point, center);
        // Fades out three radii from the model.
        let near = 1.0 - dot(off, off).sqrt() / (self.radius * 3.0);
        if far <= 0.0 || near <= 0.0 {
            return [0; 4];
        }
        let dark = 1.0 - self.lit(along(point, up, self.radius * 1e-4), random);
        let strength = FLOOR_DARKNESS * dark * (near * 2.0).min(1.0);
        [0, 0, 0, strength as u8]
    }
}

/// Traces the view of `width` x `height`, on all cores but one. `None` once
/// `stop` is set.
pub fn trace(
    model: &Model,
    camera: Camera,
    width: usize,
    height: usize,
    perspective: bool,
    stop: &AtomicBool,
) -> Option<Picture> {
    let projection = Projection::new(model, camera, [width, height], perspective);
    let (turn, scale) = (camera.turn(), projection.scale);
    // Pixels from the middle of the view: x right, y down, z towards the viewer.
    let seen = |p: Vec3| {
        let [x, y, z] = turn(sub(p, model.center)).map(|v| v * scale);
        [x, -y, z]
    };
    let mut faces = Vec::with_capacity(model.triangles());
    let mut bottom = f32::MAX;
    for (number, part) in model.parts.iter().enumerate() {
        for (triangle, corners) in part.corners.iter().enumerate() {
            let [a, b, c] = corners.map(|i| part.points[i as usize]);
            bottom = bottom.min(a[1]).min(b[1]).min(c[1]);
            let a = seen(a);
            faces.push(Face {
                a,
                u: sub(seen(b), a),
                v: sub(seen(c), a),
                part: number as u32,
                triangle: triangle as u32,
            });
        }
    }
    let up = turn([0.0, 1.0, 0.0]);
    let light = camera.light.shine();
    let scene = Scene {
        model,
        camera,
        bvh: Bvh::new(faces),
        towards: unit(light.towards),
        strength: light.strength,
        ambient: light.ambient,
        radius: (model.radius * scale).max(f32::MIN_POSITIVE),
        floor: (
            seen([model.center[0], bottom, model.center[2]]),
            [up[0], -up[1], up[2]],
        ),
    };
    let eye = projection.lens.map(|lens| lens.distance);
    let middle = projection.middle;

    let mut picture = Picture::new(&(0..width), &(0..height));
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    // Small bands, taken in turn, so that no core is left with all of the model.
    let bands = Mutex::new(picture.pixels.chunks_mut(width * 4 * BAND).enumerate());
    std::thread::scope(|scope| {
        for _ in 0..cores.saturating_sub(1).max(1) {
            scope.spawn(|| {
                while !stop.load(Ordering::Relaxed) {
                    let next = bands.lock().ok().and_then(|mut bands| bands.next());
                    let Some((band, pixels)) = next else {
                        break;
                    };
                    for (i, pixel) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                        let (x, y) = (i % width, band * BAND + i / width);
                        let screen = [x as f32 + 0.5 - middle[0], y as f32 + 0.5 - middle[1]];
                        let (from, way) = match eye {
                            Some(eye) => ([0.0, 0.0, eye], unit([screen[0], screen[1], -eye])),
                            None => ([screen[0], screen[1], scene.radius * 4.0], [0.0, 0.0, -1.0]),
                        };
                        let seed = (x as u32).wrapping_mul(73_856_093)
                            ^ (y as u32).wrapping_mul(19_349_663);
                        *pixel = scene.color(from, way, &mut Random(seed | 1));
                    }
                }
            });
        }
    });
    drop(bands);
    (!stop.load(Ordering::Relaxed)).then_some(picture)
}
