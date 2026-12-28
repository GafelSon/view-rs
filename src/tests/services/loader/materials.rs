use crate::{
    models::{Camera, Model},
    services::loader::load,
    services::renderer::{BACKGROUND, render},
    tests::support::{Folder, TRIANGLE, bytes},
};

/// Loads one triangle facing the viewer, with the given material and picture.
fn load_colored(name: &str, material: &str, colors: bool) -> Model {
    let folder = Folder::new();
    // Positions, texture coordinates that all hit the right pixel, then green corners.
    let mut data = TRIANGLE.to_vec();
    data.extend([0.75, 0.5].repeat(3));
    data.extend([0.0, 1.0, 0.0].repeat(3));
    folder.write("t.bin", bytes(&data));
    if name == "broken" {
        folder.write("t.png", "not a picture");
    } else {
        let pixels = vec![255, 0, 0, 0, 0, 255];
        let image = image::RgbImage::from_raw(2, 1, pixels).unwrap();
        image.save(folder.path().join("t.png")).unwrap();
    }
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
    load(&folder.write("t.gltf", json)).unwrap()
}

/// Which of red, green and blue appear in the drawn surface.
fn channels(model: Model) -> [bool; 3] {
    let pixels = render(&model, Camera::default(), 200, 200, false)
        .unwrap()
        .pixels;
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
