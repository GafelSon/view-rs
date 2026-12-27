use gpui::{Modifiers, MouseButton, ScrollDelta, ScrollEvent, TestAppContext, point, px};

use super::show_cube;
use crate::models::Camera;

#[gpui::test]
fn mouse_and_keys_move_the_camera(cx: &mut TestAppContext) {
    let (viewer, cx) = show_cube(cx);
    let start = Camera::default();
    let camera = |cx: &mut gpui::VisualTestContext| viewer.read_with(cx, |v, _| v.camera);
    let none = Modifiers::default();
    let at = |x: f32, y: f32| point(px(x), px(y));

    // Moving without the button does nothing.
    cx.simulate_mouse_move(at(50.0, 100.0), None, none);
    assert_eq!(camera(cx), start);

    cx.simulate_mouse_down(at(50.0, 100.0), MouseButton::Left, none);
    cx.simulate_mouse_move(at(90.0, 110.0), MouseButton::Left, none);
    let mut turned = start;
    turned.rotate(40.0, 10.0);
    assert_eq!(camera(cx), turned);

    cx.simulate_event(ScrollEvent {
        position: at(90.0, 110.0),
        delta: ScrollDelta::Pixels(at(0.0, 80.0)),
        ..Default::default()
    });
    let mut zoomed = turned;
    zoomed.zoom(80.0);
    assert_eq!(camera(cx), zoomed);

    cx.simulate_keystrokes("f");
    assert_eq!(camera(cx), start);
}
