use crate::services::loader::decode::keep_bytes;

#[test]
fn textures_keep_only_the_bytes_shown() {
    let kept = |step, keep: &[usize]| {
        let mut bytes: Vec<u8> = (0..16).collect();
        keep_bytes(&mut bytes, step, keep);
        bytes
    };
    assert_eq!(
        kept(4, &[0, 1, 2]),
        [0, 1, 2, 4, 5, 6, 8, 9, 10, 12, 13, 14]
    );
    assert_eq!(kept(8, &[1, 3, 5]), [1, 3, 5, 9, 11, 13]);
    assert_eq!(kept(4, &[1]), [1, 5, 9, 13]);
    assert_eq!(kept(1, &[0]), (0..16).collect::<Vec<u8>>());
}
