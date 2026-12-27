//! Reads glTF files.

pub(crate) mod decode;
mod geometry;
mod nodes;
mod part;
mod textures;

use std::path::Path;

use crate::models::Model;
use textures::Textures;

/// Reads every triangle of the default scene, in world space.
pub fn load(path: &Path) -> Result<Model, String> {
    let gltf::Gltf { document, blob } = gltf::Gltf::open(path).map_err(|e| e.to_string())?;
    let base = path.parent().unwrap_or(Path::new("."));
    let buffers = gltf::import_buffers(&document, Some(base), blob).map_err(|e| e.to_string())?;
    let scene = document
        .default_scene()
        .or_else(|| document.scenes().next())
        .ok_or("the file has no scene")?;

    let mut textures = Textures::new(base, &buffers);
    let mut parts = Vec::new();
    for (mesh, world) in nodes::meshes(&scene)? {
        for primitive in mesh.primitives() {
            if primitive.get(&gltf::Semantic::Positions).is_none() {
                continue;
            }
            let texture = textures.of(&primitive);
            let part = part::build(&primitive, world, texture, &buffers)?;
            if !part.corners.is_empty() {
                parts.push(part);
            }
        }
    }
    if parts.is_empty() {
        return Err("the file has no triangles to show".into());
    }
    Ok(Model::new(parts, textures.list, textures.warning))
}
