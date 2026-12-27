use crate::{services::recent, tests::support::*};

#[test]
fn recent_files_are_kept_in_a_file() {
    let store = models(&["recent.toml"]).remove(0);
    std::fs::write(&store, "files = [\"/a.glb\"]\n").unwrap();
    assert_eq!(
        recent::Recent::read(store).unwrap().files,
        [std::path::PathBuf::from("/a.glb")]
    );
}
