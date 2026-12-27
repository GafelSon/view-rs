use std::time::Duration;

use gpui::{TestAppContext, VisualTestContext};

use crate::tests::app::show_cube;

#[gpui::test]
fn the_status_line_fills_in_after_a_second(cx: &mut TestAppContext) {
    let (viewer, cx) = show_cube(cx);
    let line = |cx: &mut VisualTestContext| viewer.read_with(cx, |v, _| v.status_line());
    assert!(line(cx).starts_with("Measuring"));

    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    let line = line(cx);
    assert!(
        line.starts_with("CPU ") && line.contains("Memory "),
        "{line}"
    );
}
