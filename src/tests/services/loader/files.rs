use crate::{
    services::loader::load,
    tests::support::{Folder, bytes},
};

#[test]
fn loads_a_file_and_applies_node_transforms() {
    let folder = Folder::new();
    let nodes = r#"{"translation":[10,0,0],"children":[1]},{"scale":[2,2,2],"mesh":0}"#;
    let model = load(&folder.write_model("t.gltf", nodes, 3)).unwrap();
    let part = &model.parts[0];
    assert_eq!(part.corners, [[0, 1, 2]]);
    assert_eq!(
        part.points,
        [[10.0, 0.0, 0.0], [12.0, 0.0, 0.0], [10.0, 2.0, 0.0]]
    );
}

#[test]
fn only_vertices_in_use_are_kept() {
    let folder = Folder::new();
    // Five vertices, of which the four last form two triangles that share a side.
    let mut data = bytes(&[
        9.0, 9.0, 9.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0,
    ]);
    data.extend([1u8, 2, 3, 3, 2, 4]);
    folder.write("t.bin", data);
    let path = folder.write(
        "t.gltf",
        r#"{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],
        "meshes":[{"primitives":[{"attributes":{"POSITION":0},"indices":1}]}],
        "accessors":[
          {"bufferView":0,"componentType":5126,"count":5,"type":"VEC3","min":[0,0,0],"max":[9,9,9]},
          {"bufferView":1,"componentType":5121,"count":6,"type":"SCALAR"}],
        "bufferViews":[{"buffer":0,"byteLength":60},{"buffer":0,"byteOffset":60,"byteLength":6}],
        "buffers":[{"uri":"t.bin","byteLength":66}]}"#,
    );
    let model = load(&path).unwrap();
    assert_eq!(model.parts[0].points.len(), 4);
    assert_eq!(model.parts[0].corners, [[0, 1, 2], [2, 1, 3]]);
    // The unused vertex does not move the view.
    assert_eq!(model.center, [0.5, 0.5, 0.0]);
}
