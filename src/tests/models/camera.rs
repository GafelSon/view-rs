use crate::models::{Camera, camera::ZOOM_LIMITS};

#[test]
fn dragging_turns_with_the_pointer_and_never_flips() {
    let front = [0.0, 0.0, 1.0];
    let mut camera = Camera {
        yaw: 0.0,
        pitch: 0.0,
        zoom: 1.0,
        ..Default::default()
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
