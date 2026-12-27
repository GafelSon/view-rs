//! Walks the tree of nodes.

use std::collections::HashSet;

use crate::utils::matrix::{IDENTITY, Matrix, multiply};

/// Every mesh of the scene with its place in the world.
pub fn meshes<'a>(scene: &gltf::Scene<'a>) -> Result<Vec<(gltf::Mesh<'a>, Matrix)>, String> {
    let mut meshes = Vec::new();
    let mut pending: Vec<_> = scene.nodes().map(|node| (node, IDENTITY)).collect();
    let mut seen = HashSet::new();
    while let Some((node, parent)) = pending.pop() {
        // A valid file is a tree. A repeated node would loop forever.
        if !seen.insert(node.index()) {
            return Err("the file's node hierarchy repeats a node".into());
        }
        let world = multiply(parent, node.transform().matrix());
        pending.extend(node.children().map(|child| (child, world)));
        meshes.extend(node.mesh().map(|mesh| (mesh, world)));
    }
    Ok(meshes)
}
