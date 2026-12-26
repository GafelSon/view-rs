//! Loads triangles from glTF and draws them on the CPU.

use std::{collections::HashMap, path::Path};

use gltf::texture::WrappingMode;

pub type Vec3 = [f32; 3];

pub struct Triangle {
    points: [Vec3; 3],
    uvs: [[f32; 2]; 3],
    /// Color at each corner as sRGB from 0 to 1, multiplied with the texture.
    tints: [Vec3; 3],
    texture: Option<usize>,
}

struct Texture {
    width: usize,
    height: usize,
    /// RGB, row by row from the top.
    pixels: Vec<[u8; 3]>,
    wrap: [WrappingMode; 2],
}

impl Texture {
    /// The pixel nearest to `uv`.
    fn sample(&self, uv: [f32; 2]) -> [u8; 3] {
        let at = |value: f32, wrap: WrappingMode, size: usize| {
            let unit = match wrap {
                WrappingMode::ClampToEdge => value.clamp(0.0, 1.0),
                WrappingMode::Repeat => value - value.floor(),
                WrappingMode::MirroredRepeat => 1.0 - (value.rem_euclid(2.0) - 1.0).abs(),
            };
            ((unit * size as f32) as usize).min(size - 1)
        };
        let x = at(uv[0], self.wrap[0], self.width);
        let y = at(uv[1], self.wrap[1], self.height);
        self.pixels[y * self.width + x]
    }
}

/// Everything read from one file.
pub struct Scene {
    triangles: Vec<Triangle>,
    textures: Vec<Texture>,
    /// What could not be shown.
    warning: Option<String>,
}

pub const BACKGROUND: [u8; 4] = [0x24, 0x20, 0x1e, 0xff]; // BGRA

const CUBE_COLOR: Vec3 = [0.59, 0.75, 0.9]; // RGB
const FILL: f32 = 0.9;

const DRAG_SPEED: f32 = 0.5; // degrees per pixel dragged
const MAX_PITCH: f32 = 89.0; // degrees; further would turn the model over
const ZOOM_SPEED: f32 = 0.005; // per pixel scrolled
const ZOOM_LIMITS: (f32, f32) = (0.1, 20.0);

/// Where the model is seen from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    yaw: f32,
    pitch: f32,
    zoom: f32,
}

impl Default for Camera {
    /// Shows the front, right and top.
    fn default() -> Self {
        Self {
            yaw: -35.0,
            pitch: 25.0,
            zoom: 1.0,
        }
    }
}

impl Camera {
    /// Turns the model with a drag of `dx`, `dy` pixels (y down).
    pub fn rotate(&mut self, dx: f32, dy: f32) {
        self.yaw = (self.yaw + dx * DRAG_SPEED) % 360.0;
        self.pitch = (self.pitch + dy * DRAG_SPEED).clamp(-MAX_PITCH, MAX_PITCH);
    }

    /// Scrolling up enlarges the model.
    pub fn zoom(&mut self, scroll: f32) {
        let (min, max) = ZOOM_LIMITS;
        self.zoom = (self.zoom * (scroll * ZOOM_SPEED).exp()).clamp(min, max);
    }

    fn turn(&self) -> impl Fn(Vec3) -> Vec3 {
        let (sin_yaw, cos_yaw) = self.yaw.to_radians().sin_cos();
        let (sin_pitch, cos_pitch) = self.pitch.to_radians().sin_cos();
        move |p| {
            let x = cos_yaw * p[0] + sin_yaw * p[2];
            let z = -sin_yaw * p[0] + cos_yaw * p[2];
            let y = cos_pitch * p[1] - sin_pitch * z;
            [x, y, sin_pitch * p[1] + cos_pitch * z]
        }
    }
}

/// Triangles with the sphere around them, which stays the same size at any angle.
pub struct Model {
    triangles: Vec<Triangle>,
    textures: Vec<Texture>,
    pub warning: Option<String>,
    center: Vec3,
    radius: f32,
}

impl Model {
    pub fn new(scene: Scene) -> Self {
        let Scene {
            triangles,
            textures,
            warning,
        } = scene;
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        for p in triangles.iter().flat_map(|t| &t.points) {
            for i in 0..3 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
        let center: Vec3 = std::array::from_fn(|i| (min[i] + max[i]) / 2.0);
        let radius = triangles
            .iter()
            .flat_map(|t| &t.points)
            .map(|p| {
                let d: Vec3 = std::array::from_fn(|i| p[i] - center[i]);
                d[0].hypot(d[1]).hypot(d[2])
            })
            .fold(0.0, f32::max);
        Self {
            triangles,
            textures,
            warning,
            center,
            radius,
        }
    }
}

/// A cube centred on the origin.
pub fn cube() -> Scene {
    let mut triangles = Vec::new();
    for axis in 0..3 {
        for side in [-1.0, 1.0] {
            let corner = |u: f32, v: f32| {
                let mut p = [0.0; 3];
                p[axis] = side;
                p[(axis + 1) % 3] = u;
                p[(axis + 2) % 3] = v;
                p
            };
            let [a, b, c, d] = [
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ];
            triangles.extend([[a, b, c], [a, c, d]].map(|points| Triangle {
                points,
                uvs: [[0.0; 2]; 3],
                tints: [CUBE_COLOR; 3],
                texture: None,
            }));
        }
    }
    Scene {
        triangles,
        textures: Vec::new(),
        warning: None,
    }
}

/// Reads every triangle of the default scene, in world space.
pub fn load(path: &Path) -> Result<Scene, String> {
    let gltf::Gltf { document, blob } = gltf::Gltf::open(path).map_err(|e| e.to_string())?;
    let base = path.parent().unwrap_or(Path::new("."));
    let buffers = gltf::import_buffers(&document, Some(base), blob).map_err(|e| e.to_string())?;

    let scene = document
        .default_scene()
        .or_else(|| document.scenes().next())
        .ok_or("the file has no scene")?;

    let mut triangles = Vec::new();
    let mut textures = Vec::new();
    // Document texture number to place in `textures`, or `None` if unreadable.
    let mut loaded = HashMap::new();
    let mut warning = None;
    let identity = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let mut pending: Vec<_> = scene.nodes().map(|node| (node, identity)).collect();

    let mut seen = std::collections::HashSet::new();

    while let Some((node, parent)) = pending.pop() {
        // A valid file is a tree. A repeated node would loop forever.
        if !seen.insert(node.index()) {
            return Err("the file's node hierarchy repeats a node".into());
        }
        let world = multiply(parent, node.transform().matrix());
        pending.extend(node.children().map(|child| (child, world)));

        let Some(mesh) = node.mesh() else { continue };
        for primitive in mesh.primitives() {
            let reader = primitive.reader(|b| buffers.get(b.index()).map(|d| d.0.as_slice()));
            let Some(positions) = reader.read_positions() else {
                continue;
            };
            let points: Vec<Vec3> = positions.map(|p| transform(world, p)).collect();
            let indices: Vec<usize> = match reader.read_indices() {
                Some(indices) => indices.into_u32().map(|i| i as usize).collect(),
                None => (0..points.len()).collect(),
            };

            let material = primitive.material().pbr_metallic_roughness();
            let factor = material.base_color_factor();
            let colors: Option<Vec<[f32; 4]>> = reader
                .read_colors(0)
                .map(|colors| colors.into_rgba_f32().collect());

            let mut texture = None;
            let mut uvs = Vec::new();
            if let Some(info) = material.base_color_texture()
                && let Some(coords) = reader.read_tex_coords(info.tex_coord())
            {
                uvs = coords.into_f32().collect();
                let source = info.texture();
                texture = *loaded.entry(source.index()).or_insert_with(|| {
                    match load_texture(&source, base, &buffers) {
                        Ok(image) => {
                            textures.push(image);
                            Some(textures.len() - 1)
                        }
                        Err(reason) => {
                            warning = Some(format!("A texture could not be read: {reason}"));
                            None
                        }
                    }
                });
            }

            use gltf::mesh::Mode;
            let corners: Vec<[usize; 3]> = match primitive.mode() {
                Mode::Triangles => indices
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(|c| [c[0], c[1], c[2]])
                    .collect(),
                Mode::TriangleStrip => indices.windows(3).map(|w| [w[0], w[1], w[2]]).collect(),
                Mode::TriangleFan => (1..indices.len().saturating_sub(1))
                    .map(|i| [indices[0], indices[i], indices[i + 1]])
                    .collect(),
                _ => continue, // points and lines are not drawn
            };

            for corner in corners {
                let [Some(&a), Some(&b), Some(&c)] = corner.map(|i| points.get(i)) else {
                    return Err("the file has an index outside its vertex list".into());
                };
                if ![a, b, c].as_flattened().iter().all(|v| v.is_finite()) {
                    continue;
                }
                triangles.push(Triangle {
                    points: [a, b, c],
                    uvs: corner.map(|i| uvs.get(i).copied().unwrap_or_default()),
                    tints: corner.map(|i| {
                        let color = colors.as_ref().and_then(|c| c.get(i));
                        let color = color.copied().unwrap_or([1.0; 4]);
                        std::array::from_fn(|k| to_srgb(factor[k] * color[k]))
                    }),
                    texture,
                });
            }
        }
    }

    if triangles.is_empty() {
        return Err("the file has no triangles to show".into());
    }
    Ok(Scene {
        triangles,
        textures,
        warning,
    })
}

/// glTF stores color factors as linear light; screens expect sRGB.
fn to_srgb(linear: f32) -> f32 {
    let linear = linear.clamp(0.0, 1.0);
    if linear <= 0.003_130_8 {
        linear * 12.92
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    }
}

fn load_texture(
    texture: &gltf::Texture,
    base: &Path,
    buffers: &[gltf::buffer::Data],
) -> Result<Texture, String> {
    let source = texture.source().source();
    // The library panics, rather than failing, on a view past the end of its buffer.
    if let gltf::image::Source::View { view, .. } = &source {
        let length = buffers.get(view.buffer().index()).map_or(0, |b| b.len());
        if view.offset().saturating_add(view.length()) > length {
            return Err("the picture lies outside the file's data".into());
        }
    }
    let data =
        gltf::image::Data::from_source(source, Some(base), buffers).map_err(|e| e.to_string())?;

    use gltf::image::Format;
    // Bytes per pixel, where red, green and blue sit, and the high byte of 16-bit values.
    let (step, channels) = match data.format {
        Format::R8 => (1, [0, 0, 0]),
        Format::R8G8 => (2, [0, 0, 0]), // gray and alpha
        Format::R8G8B8 => (3, [0, 1, 2]),
        Format::R8G8B8A8 => (4, [0, 1, 2]),
        Format::R16 => (2, [1, 1, 1]),
        Format::R16G16 => (4, [1, 1, 1]),
        Format::R16G16B16 => (6, [1, 3, 5]),
        Format::R16G16B16A16 => (8, [1, 3, 5]),
        _ => return Err("its pixel format is not supported".into()),
    };
    let (width, height) = (data.width as usize, data.height as usize);
    let pixels: Vec<[u8; 3]> = data
        .pixels
        .chunks_exact(step)
        .map(|p| channels.map(|c| p[c]))
        .collect();
    if pixels.is_empty() || pixels.len() != width * height {
        return Err("the picture is incomplete".into());
    }
    let sampler = texture.sampler();
    Ok(Texture {
        width,
        height,
        pixels,
        wrap: [sampler.wrap_s(), sampler.wrap_t()],
    })
}

/// Column-major, as glTF stores matrices.
fn multiply(a: [[f32; 4]; 4], b: [[f32; 4]; 4]) -> [[f32; 4]; 4] {
    std::array::from_fn(|col| {
        std::array::from_fn(|row| (0..4).map(|k| a[k][row] * b[col][k]).sum())
    })
}

fn transform(m: [[f32; 4]; 4], p: Vec3) -> Vec3 {
    std::array::from_fn(|row| m[0][row] * p[0] + m[1][row] * p[1] + m[2][row] * p[2] + m[3][row])
}

/// Draws the model into a `width` x `height` BGRA picture.
pub fn render(model: &Model, camera: Camera, width: usize, height: usize) -> Vec<u8> {
    let mut pixels = BACKGROUND.repeat(width * height);
    let mut depth = vec![f32::NEG_INFINITY; width * height];

    let turn = camera.turn();
    let fit = width.min(height) as f32 * FILL / (2.0 * model.radius).max(f32::MIN_POSITIVE);
    let scale = fit * camera.zoom;

    for triangle in &model.triangles {
        // Screen space: x right, y down, z towards the viewer.
        let [a, b, c] = triangle.points.map(|p| {
            let p = turn(std::array::from_fn(|i| p[i] - model.center[i]));
            [
                p[0] * scale + width as f32 / 2.0,
                height as f32 / 2.0 - p[1] * scale,
                p[2] * scale,
            ]
        });

        let u: Vec3 = std::array::from_fn(|i| b[i] - a[i]);
        let v: Vec3 = std::array::from_fn(|i| c[i] - a[i]);
        let normal = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let area = normal[2];
        let length = normal.iter().map(|n| n * n).sum::<f32>().sqrt();
        if area == 0.0 || !length.is_finite() {
            continue; // seen edge-on
        }

        // Both sides are lit, so inconsistent winding still shows.
        let facing = area.signum();
        let light = [-0.33, -0.67, 0.67];
        let diffuse = (0..3)
            .map(|i| facing * normal[i] / length * light[i])
            .sum::<f32>();
        let shade = 0.35 + 0.65 * diffuse.max(0.0);
        let texture = triangle.texture.map(|i| &model.textures[i]);
        let [t0, t1, t2] = triangle.tints;
        let [uv0, uv1, uv2] = triangle.uvs;

        let low = |i: usize| a[i].min(b[i]).min(c[i]).max(0.0) as usize;
        let high = |i: usize, size: usize| (a[i].max(b[i]).max(c[i]).ceil() as usize).min(size);
        for y in low(1)..high(1, height) {
            for x in low(0)..high(0, width) {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let wb = ((px - a[0]) * v[1] - (py - a[1]) * v[0]) / area;
                let wc = ((py - a[1]) * u[0] - (px - a[0]) * u[1]) / area;
                if wb < 0.0 || wc < 0.0 || wb + wc > 1.0 {
                    continue;
                }
                let z = a[2] + wb * u[2] + wc * v[2];
                let at = y * width + x;
                if z > depth[at] {
                    depth[at] = z;
                    let wa = 1.0 - wb - wc;
                    let texel = texture.map_or([255; 3], |t| {
                        t.sample(std::array::from_fn(|i| {
                            wa * uv0[i] + wb * uv1[i] + wc * uv2[i]
                        }))
                    });
                    let [r, g, b]: [u8; 3] = std::array::from_fn(|i| {
                        let tint = wa * t0[i] + wb * t1[i] + wc * t2[i];
                        (f32::from(texel[i]) * tint * shade).round() as u8
                    });
                    pixels[at * 4..at * 4 + 4].copy_from_slice(&[b, g, r, 0xff]);
                }
            }
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const SIZE: usize = 200;

    /// Bounding box of everything that is not background: [left, top, right, bottom].
    fn drawn(pixels: &[u8]) -> [usize; 4] {
        let mut b = [SIZE, SIZE, 0, 0];
        for (i, p) in pixels.as_chunks::<4>().0.iter().enumerate() {
            if *p != BACKGROUND {
                let (x, y) = (i % SIZE, i / SIZE);
                b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
            }
        }
        b
    }

    #[test]
    fn cube_shows_three_differently_shaded_faces() {
        let pixels = render(&Model::new(cube()), Camera::default(), SIZE, SIZE);
        let shades: HashSet<&[u8; 4]> = pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| **p != BACKGROUND)
            .collect();
        assert_eq!(shades.len(), 3);
    }

    #[test]
    fn huge_and_tiny_models_stay_inside_the_picture_at_any_angle() {
        for factor in [1e-6, 1.0, 1e6] {
            let mut scene = cube();
            for t in &mut scene.triangles {
                t.points = t.points.map(|p| p.map(|v| (v + 5.0) * factor));
            }
            let model = Model::new(scene);
            let mut camera = Camera::default();
            for _ in 0..24 {
                camera.rotate(31.0, 17.0);
                let [left, top, right, bottom] = drawn(&render(&model, camera, SIZE, SIZE));
                assert!(left > 0 && top > 0 && right < SIZE - 1 && bottom < SIZE - 1);
                assert!((right - left).max(bottom - top) > SIZE / 2);
            }
        }
    }

    #[test]
    fn dragging_turns_with_the_pointer_and_never_flips() {
        let front = [0.0, 0.0, 1.0];
        let mut camera = Camera {
            yaw: 0.0,
            pitch: 0.0,
            zoom: 1.0,
        };
        camera.rotate(20.0, 0.0);
        assert!(
            camera.turn()(front)[0] > 0.0,
            "drag right moves the front right"
        );
        camera.rotate(0.0, 20.0);
        assert!(
            camera.turn()(front)[1] < 0.0,
            "drag down moves the front down"
        );

        for drag in [1e6, -1e6] {
            camera.rotate(0.0, drag);
            assert!(camera.turn()([0.0, 1.0, 0.0])[1] > 0.0, "up stays up");
        }
    }

    #[test]
    fn zoom_stays_within_its_limits() {
        let mut camera = Camera::default();
        camera.zoom(100.0);
        assert!(camera.zoom > 1.0);
        camera.zoom(1e9);
        assert_eq!(camera.zoom, ZOOM_LIMITS.1);
        camera.zoom(-1e9);
        assert_eq!(camera.zoom, ZOOM_LIMITS.0);
    }

    #[test]
    fn loads_a_file_and_applies_node_transforms() {
        let dir = std::env::temp_dir().join(format!("view-rs-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let data: Vec<u8> = [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        std::fs::write(dir.join("t.bin"), data).unwrap();
        std::fs::write(
            dir.join("t.gltf"),
            r#"{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],
            "nodes":[{"translation":[10,0,0],"children":[1]},{"scale":[2,2,2],"mesh":0}],
            "meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],
            "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}],
            "bufferViews":[{"buffer":0,"byteLength":36}],
            "buffers":[{"uri":"t.bin","byteLength":36}]}"#,
        )
        .unwrap();

        let loaded = load(&dir.join("t.gltf"));
        std::fs::remove_dir_all(&dir).unwrap();
        let points: Vec<_> = loaded.unwrap().triangles.iter().map(|t| t.points).collect();
        assert_eq!(
            points,
            vec![[[10.0, 0.0, 0.0], [12.0, 0.0, 0.0], [10.0, 2.0, 0.0]]]
        );
    }

    #[test]
    fn damaged_files_report_a_reason() {
        let dir = std::env::temp_dir().join(format!("view-rs-bad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("t.bin"), [0u8; 36]).unwrap();
        let load_with = |nodes: &str, count: usize| {
            let json = format!(
                r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],
                "nodes":[{nodes}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}}}}]}}],
                "accessors":[{{"bufferView":0,"componentType":5126,"count":{count},"type":"VEC3","min":[0,0,0],"max":[1,1,0]}}],
                "bufferViews":[{{"buffer":0,"byteLength":36}}],
                "buffers":[{{"uri":"t.bin","byteLength":36}}]}}"#
            );
            std::fs::write(dir.join("t.gltf"), json).unwrap();
            load(&dir.join("t.gltf"))
        };

        let looping = load_with(r#"{"mesh":0,"children":[1]},{"children":[0]}"#, 3);
        let too_short = load_with(r#"{"mesh":0}"#, 3000);
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(looping.is_err());
        assert!(too_short.is_err());
    }

    /// Loads one triangle facing the viewer, with the given material and picture.
    fn load_colored(name: &str, material: &str, colors: bool) -> Scene {
        let dir = std::env::temp_dir().join(format!("view-rs-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // Positions, texture coordinates that all hit the right pixel, then green corners.
        let data: Vec<u8> = [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]
            .into_iter()
            .chain([0.75, 0.5, 0.75, 0.5, 0.75, 0.5])
            .chain([0.0, 1.0, 0.0].repeat(3))
            .flat_map(|v| v.to_le_bytes())
            .collect();
        std::fs::write(dir.join("t.bin"), data).unwrap();
        image::RgbImage::from_fn(2, 1, |x, _| {
            image::Rgb([[255, 0, 0], [0, 0, 255]][x as usize])
        })
        .save(dir.join("t.png"))
        .unwrap();
        let color = if colors { r#","COLOR_0":2"# } else { "" };
        let json = format!(
            r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0}}],
            "meshes":[{{"primitives":[{{"attributes":{{"POSITION":0,"TEXCOORD_0":1{color}}},"material":0}}]}}],
            "materials":[{{"pbrMetallicRoughness":{{{material}}}}}],
            "textures":[{{"source":0}}],"images":[{{"uri":"t.png"}}],
            "accessors":[
              {{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}},
              {{"bufferView":1,"componentType":5126,"count":3,"type":"VEC2"}},
              {{"bufferView":2,"componentType":5126,"count":3,"type":"VEC3"}}],
            "bufferViews":[{{"buffer":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":24}},
              {{"buffer":0,"byteOffset":60,"byteLength":36}}],
            "buffers":[{{"uri":"t.bin","byteLength":96}}]}}"#
        );
        std::fs::write(dir.join("t.gltf"), json).unwrap();
        if name == "broken" {
            std::fs::write(dir.join("t.png"), "not a picture").unwrap();
        }
        let scene = load(&dir.join("t.gltf"));
        std::fs::remove_dir_all(&dir).unwrap();
        scene.unwrap()
    }

    /// Which of red, green and blue appear in the drawn surface.
    fn channels(scene: Scene) -> [bool; 3] {
        let pixels = render(&Model::new(scene), Camera::default(), SIZE, SIZE);
        let surface: Vec<_> = pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| **p != BACKGROUND)
            .collect();
        assert!(!surface.is_empty());
        [2, 1, 0].map(|i| surface.iter().any(|p| p[i] > 0))
    }

    #[test]
    fn material_texture_and_vertex_colors_reach_the_picture() {
        let red = r#""baseColorFactor":[1,0,0,1]"#;
        let textured = r#""baseColorTexture":{"index":0}"#;
        assert_eq!(
            channels(load_colored("factor", red, false)),
            [true, false, false]
        );
        assert_eq!(
            channels(load_colored("texture", textured, false)),
            [false, false, true]
        );
        assert_eq!(
            channels(load_colored("vertex", "", true)),
            [false, true, false]
        );
    }

    #[test]
    fn unreadable_texture_warns_and_still_shows_the_model() {
        let scene = load_colored("broken", r#""baseColorTexture":{"index":0}"#, false);
        assert!(scene.warning.as_ref().unwrap().contains("texture"));
        assert_eq!(channels(scene), [true, true, true]);
    }

    #[test]
    fn texture_coordinates_wrap_as_the_file_asks() {
        let sample = |wrap, u| {
            let texture = Texture {
                width: 4,
                height: 1,
                pixels: (0..4).map(|i| [i; 3]).collect(),
                wrap: [wrap; 2],
            };
            texture.sample([u, 0.0])[0]
        };
        assert_eq!(sample(WrappingMode::Repeat, 1.3), 1);
        assert_eq!(sample(WrappingMode::Repeat, -0.1), 3);
        assert_eq!(sample(WrappingMode::MirroredRepeat, 1.1), 3);
        assert_eq!(sample(WrappingMode::ClampToEdge, 7.0), 3);
    }

    #[test]
    fn missing_file_reports_a_reason() {
        assert!(load(Path::new("/no/such/model.glb")).err().is_some());
    }
}
