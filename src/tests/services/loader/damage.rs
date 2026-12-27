use std::path::Path;

use crate::{services::loader::load, tests::support::Folder};

#[test]
fn damaged_files_report_a_reason() {
    let folder = Folder::new();
    let looping = r#"{"mesh":0,"children":[1]},{"children":[0]}"#;
    assert!(load(&folder.write_model("loop.gltf", looping, 3)).is_err());
    assert!(load(&folder.write_model("short.gltf", r#"{"mesh":0}"#, 3000)).is_err());
}

#[test]
fn missing_file_reports_a_reason() {
    assert!(load(Path::new("/no/such/model.glb")).err().is_some());
}
