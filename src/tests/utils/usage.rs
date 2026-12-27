use crate::utils::usage::describe;

#[test]
fn usage_is_a_share_of_the_whole_computer() {
    // One core of ten fully busy, and 160 MB of 16 GB.
    let line = describe(100.0, 10, 160 << 20, 16 << 30);
    assert!(line.contains("CPU 10.0%"), "{line}");
    assert!(line.contains("Memory 1.0% (160 MB)"), "{line}");
}
