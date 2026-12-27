use crate::models::Model;

#[test]
fn a_model_keeps_shared_corners_once() {
    let cube = Model::cube();
    assert_eq!(cube.parts[0].corners.len(), 12);
    assert_eq!(cube.parts[0].points.len(), 8);
    assert_eq!(cube.center, [0.0; 3]);
    assert!((cube.radius - 3f32.sqrt()).abs() < 1e-6);
}
