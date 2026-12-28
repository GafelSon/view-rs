//! The controls in the corner of the canvas, laid out like those of Blender: a
//! compass of the axes, and round buttons under it.

use gpui::{
    AnyElement, FontWeight, MouseButton, MouseDownEvent, PathBuilder, Rgba, canvas, point, rgb,
};
use ui::{Tooltip, prelude::*};

use super::theme::GAP;
use crate::{
    app::{Tool, Viewer},
    models::{Camera, Vec3},
};

// Even numbers throughout, so that everything centers on whole pixels.
const COMPASS: f32 = 84.;
const ARM: f32 = 30.; // from the middle of the compass to a ball
const BALL: f32 = 18.;
const RIM: f32 = 2.; // of a ball
const BUTTON: f32 = 32.;
const PAD: f32 = 4.; // around and between the buttons
const ROUND: f32 = 10.; // as the islands

/// One end of an axis. They are named as Blender names them, where z points up.
struct End {
    name: &'static str,
    /// In the model, where y points up.
    towards: Vec3,
    color: u32,
    /// The angles that look straight along it: yaw, pitch.
    view: [f32; 2],
}

const RED: u32 = 0xf63652;
const GREEN: u32 = 0x6fa41b;
const BLUE: u32 = 0x2f83e3;

#[rustfmt::skip]
const ENDS: [End; 6] = [
    End { name: "X", towards: [1., 0., 0.], color: RED, view: [-90., 0.] },
    End { name: "-X", towards: [-1., 0., 0.], color: RED, view: [90., 0.] },
    End { name: "Y", towards: [0., 0., -1.], color: GREEN, view: [180., 0.] },
    End { name: "-Y", towards: [0., 0., 1.], color: GREEN, view: [0., 0.] },
    End { name: "Z", towards: [0., 1., 0.], color: BLUE, view: [0., 90.] },
    End { name: "-Z", towards: [0., -1., 0.], color: BLUE, view: [0., -90.] },
];

fn compass(camera: Camera, cx: &mut Context<Viewer>) -> AnyElement {
    let turn = camera.turn();
    // Where each ball is, and how near: the far ones are put down first.
    let mut ends: Vec<_> = ENDS
        .iter()
        .map(|end| {
            let [x, y, depth] = turn(end.towards);
            let at = [x, -y].map(|v| COMPASS / 2. + (v * ARM).round());
            (end, at, depth)
        })
        .collect();
    ends.sort_by(|a, b| a.2.total_cmp(&b.2));

    let arms: Vec<_> = ends
        .iter()
        .map(|(end, at, _)| {
            let near = !end.name.starts_with('-');
            let mut color = rgb(end.color);
            color.a = if near { 1.0 } else { 0.5 };
            (*at, color, near)
        })
        .collect();
    let lines = canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let place = |[x, y]: [f32; 2]| bounds.origin + point(px(x), px(y));
            for (at, color, near) in arms {
                let mut path = if near {
                    PathBuilder::stroke(px(2.))
                } else {
                    PathBuilder::stroke(px(1.)).dash_array(&[px(3.), px(3.)])
                };
                path.move_to(place([COMPASS / 2.; 2]));
                path.line_to(place(at));
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            }
        },
    )
    .absolute()
    .size_full();

    let background: Rgba = cx.theme().colors().editor_background.into();
    let balls = ends.into_iter().map(|(end, [x, y], _)| {
        let positive = !end.name.starts_with('-');
        let color = rgb(end.color);
        let [yaw, pitch] = end.view;
        div()
            .id(end.name)
            .debug_selector(|| format!("axis-{}", end.name))
            .absolute()
            .left(px(x - BALL / 2.))
            .top(px(y - BALL / 2.))
            .size(px(BALL))
            .rounded_full()
            .border(px(RIM))
            .border_color(color)
            // The far side of an axis is hollow.
            .bg(if positive { color } else { background })
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|style| style.border_color(gpui::white()).text_color(gpui::white()))
            .text_size(px(10.))
            .line_height(px(BALL - 2. * RIM))
            .font_weight(FontWeight::BOLD)
            .text_color(if positive {
                gpui::black()
            } else {
                gpui::transparent_black()
            })
            .child(end.name)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |viewer, _, _, cx| {
                    cx.stop_propagation();
                    viewer.camera.look(yaw, pitch);
                    cx.notify();
                }),
            )
    });
    let balls: Vec<_> = balls.collect();
    let hover = cx.theme().colors().element_hover;
    div()
        .id("compass")
        .debug_selector(|| "compass".into())
        .relative()
        .size(px(COMPASS))
        .rounded(px(ROUND))
        .hover(move |style| style.bg(hover))
        // Dragging it turns the model.
        .on_mouse_down(MouseButton::Left, grab(Tool::Orbit, cx))
        .child(lines)
        .children(balls)
        .into_any_element()
}

/// Starts a drag that the canvas follows.
fn grab(
    tool: Tool,
    cx: &mut Context<Viewer>,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + use<> {
    let viewer = cx.entity();
    move |event, _, cx| {
        cx.stop_propagation();
        viewer.update(cx, |viewer, _| {
            viewer.tool = tool;
            viewer.drag_from = Some(event.position);
        });
    }
}

fn button(
    name: &'static str,
    icon: &'static str,
    tip: &'static str,
    cx: &App,
) -> gpui::Stateful<Div> {
    let colors = cx.theme().colors();
    let hover = colors.element_hover;
    div()
        .id(name)
        .debug_selector(move || name.into())
        .size(px(BUTTON))
        .rounded_md()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .tooltip(Tooltip::text(tip))
        .child(Icon::from_path(icon).size(IconSize::Medium))
}

impl Viewer {
    /// `None` unless its extension is installed.
    pub(crate) fn navigator(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.navigator {
            return None;
        }
        let zoom = button(
            "navigator-zoom",
            "icons/navigator_zoom.svg",
            "Drag up or down to zoom",
            cx,
        )
        .on_mouse_down(MouseButton::Left, grab(Tool::Zoom, cx));
        let pan = button(
            "navigator-pan",
            "icons/navigator_hand.svg",
            "Drag to move",
            cx,
        )
        .on_mouse_down(MouseButton::Left, grab(Tool::Pan, cx));
        let home = button(
            "navigator-home",
            "icons/navigator_camera.svg",
            "Starting view",
            cx,
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|viewer, _, _, cx| {
                cx.stop_propagation();
                viewer.camera = Camera::default();
                cx.notify();
            }),
        );
        let lens = button(
            "navigator-lens",
            "icons/navigator_perspective.svg",
            "Perspective on or off",
            cx,
        )
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|viewer, _, _, cx| {
                cx.stop_propagation();
                viewer.camera.toggle_perspective(viewer.drawing.grid());
                cx.notify();
            }),
        );
        let colors = cx.theme().colors();
        // Attached to the right edge of the canvas, so only its left is round.
        let buttons = v_flex()
            .debug_selector(|| "navigator-buttons".into())
            .p(px(PAD))
            .gap(px(PAD))
            .rounded_l(px(ROUND))
            .border_1()
            .border_r_0()
            .border_color(colors.border)
            .bg(colors.elevated_surface_background)
            .children([zoom, pan, home, lens]);
        let controls = v_flex()
            .absolute()
            .top(GAP)
            .right_0()
            .items_end()
            .gap(GAP)
            .child(div().mr(GAP).child(compass(self.camera, cx)))
            .child(buttons);
        Some(controls.into_any_element())
    }
}
