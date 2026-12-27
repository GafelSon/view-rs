//! What stands in the canvas and the right panel while no model is open: Zed's
//! welcome page, over a floor grid in perspective, and its empty project panel.

use gpui::{Action, Bounds, ContentMask, Hsla, PathBuilder, canvas, fill, point, size};
use ui::{ButtonLike, Divider, DividerColor, Headline, KeyBinding, Tooltip, prelude::*};

use crate::{
    app::{
        OpenExtensions, OpenFiles, OpenKeymap, OpenRecent1, OpenRecent2, OpenRecent3, OpenRecent4,
        OpenRecent5, ToggleFilePicker, ToggleThemeSelector, Viewer,
    },
    services::recent::recent,
    utils::file,
};

pub(crate) fn recent_action(index: usize) -> Box<dyn Action> {
    match index {
        0 => Box::new(OpenRecent1),
        1 => Box::new(OpenRecent2),
        2 => Box::new(OpenRecent3),
        3 => Box::new(OpenRecent4),
        _ => Box::new(OpenRecent5),
    }
}

/// Where the horizon is, from the top, as a share of the height.
pub(crate) const HORIZON: f32 = 0.6;

/// The farthest the floor is drawn, in multiples of the nearest depth.
pub(crate) const FAR: f32 = 12.;

/// Lines are fainter the farther they are, in steps of one band.
pub(crate) const BANDS: usize = 8;

/// A floor seen from above its near edge, which is the bottom of `bounds`.
pub(crate) fn paint_grid(bounds: Bounds<Pixels>, color: Hsla, window: &mut Window) {
    let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let horizon = height * HORIZON;
    // The width of a square at the near edge.
    let cell = (width / 9.).max(60.);
    let at = |across: f32, depth: f32| {
        bounds.origin
            + point(
                px(width / 2. + across * cell / depth),
                px(horizon + (height - horizon) / depth),
            )
    };
    // Enough lines into the distance to fill the width at the far edge.
    let sides = (width / 2. * FAR / cell).ceil() as i32;
    let depth_of = |band: usize| FAR.powf(band as f32 / BANDS as f32);

    for band in 0..BANDS {
        let (near, far) = (depth_of(band), depth_of(band + 1));
        let fade = 1. - band as f32 / BANDS as f32;
        let color = color.opacity(fade * fade);
        // One path each: GPUI keeps tiles for all that a path spans, which for
        // the lines of a band together costs about 4 MB.
        for side in -sides..=sides {
            let mut line = PathBuilder::stroke(px(1.));
            line.move_to(at(side as f32, near));
            line.line_to(at(side as f32, far));
            match line.build() {
                Ok(line) => window.paint_path(line, color),
                Err(error) => eprintln!("could not draw the grid: {error}"),
            }
        }
        // The lines across, a third of a square apart in depth.
        let mut depth = 1.;
        while depth <= FAR {
            if depth >= near && depth < far {
                // Level, so a thin rectangle does.
                let top_left = point(bounds.left(), at(0., depth).y - px(0.5));
                let line = Bounds::new(top_left, size(bounds.size.width, px(1.)));
                window.paint_quad(fill(line, color));
            }
            depth += 1. / 3.;
        }
    }
}

/// Zed's: small capitals and a line.
pub(crate) fn header(title: &'static str, cx: &App) -> impl IntoElement {
    h_flex()
        .px_1()
        .mb_2()
        .gap_2()
        .child(
            Label::new(title)
                .buffer_font(cx)
                .color(Color::Muted)
                .size(LabelSize::XSmall),
        )
        .child(Divider::horizontal().color(DividerColor::BorderVariant))
}

/// A line of the welcome page: what it does and, at the end, its keys.
pub(crate) fn line(
    id: impl Into<ElementId>,
    icon: IconName,
    label: impl Into<SharedString>,
    action: &dyn Action,
    cx: &App,
) -> ButtonLike {
    ButtonLike::new(id)
        .full_width()
        .size(ButtonSize::Medium)
        .child(
            h_flex()
                .w_full()
                .min_w_0()
                .gap_2()
                .justify_between()
                .child(
                    h_flex()
                        .min_w_0()
                        .gap_2()
                        .child(Icon::new(icon).color(Color::Muted).size(IconSize::Small))
                        .child(Label::new(label).truncate()),
                )
                .child(KeyBinding::for_action(action, cx).size(rems_from_px(12_f32))),
        )
}

impl Viewer {
    pub(crate) fn empty_canvas(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let color = cx.theme().colors().text_muted.opacity(0.35);
        let grid = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                window.with_content_mask(Some(ContentMask { bounds }), |window| {
                    paint_grid(bounds, color, window);
                });
            },
        );
        let start: [(&str, IconName, &str, Box<dyn Action>); 4] = [
            (
                "open-files",
                IconName::FolderOpen,
                "Open Local Files",
                Box::new(OpenFiles),
            ),
            (
                "extensions",
                IconName::Blocks,
                "Explore Extensions",
                Box::new(OpenExtensions),
            ),
            (
                "theme",
                IconName::Settings,
                "Select Theme",
                Box::new(ToggleThemeSelector),
            ),
            (
                "keymap",
                IconName::Keyboard,
                "Customize Keymaps",
                Box::new(OpenKeymap),
            ),
        ];
        let start: Vec<_> = start
            .into_iter()
            .map(|(id, icon, label, action)| {
                let button =
                    line(id, icon, label, action.as_ref(), cx).on_click(move |_, window, cx| {
                        window.dispatch_action(action.boxed_clone(), cx)
                    });
                div()
                    .debug_selector(move || format!("start-{id}"))
                    .child(button)
            })
            .collect();
        let recent: Vec<_> = recent(cx)
            .into_iter()
            .enumerate()
            .map(|(index, path)| {
                let name = file::name(&path);
                let full = path.display().to_string();
                let action = recent_action(index);
                let button = line(("recent", index), IconName::Box, name, action.as_ref(), cx)
                    .tooltip(Tooltip::text(full))
                    .on_click(cx.listener(move |viewer, _, _, cx| {
                        viewer.open_files(vec![path.clone()], cx);
                    }));
                div()
                    .debug_selector(move || format!("welcome-recent-{index}"))
                    .child(button)
            })
            .collect();
        let title = if recent.is_empty() {
            "Welcome to GafView"
        } else {
            "Welcome back to GafView"
        };
        let problem = self
            .problem
            .clone()
            .map(|reason| Label::new(reason).color(Color::Error));
        let welcome = v_flex()
            .debug_selector(|| "empty-canvas".into())
            .w_full()
            .max_w(px(448.))
            .gap_6()
            .child(
                h_flex()
                    .justify_center()
                    .mb_4()
                    .gap_4()
                    .child(Icon::new(IconName::Box).size(IconSize::Custom(rems_from_px(45_f32))))
                    .child(
                        v_flex().child(Headline::new(title)).child(
                            Label::new("Drop a model here to begin")
                                .size(LabelSize::Small)
                                .color(Color::Muted)
                                .italic(),
                        ),
                    ),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(header("GET STARTED", cx))
                    .children(start),
            )
            .when(!recent.is_empty(), |this| {
                this.child(
                    v_flex()
                        .gap_1()
                        .child(header("RECENT FILES", cx))
                        .children(recent),
                )
            })
            .children(problem);
        div()
            .relative()
            .flex_1()
            .min_h_0()
            // Clear of the round corners of an island.
            .child(grid.absolute().top_0().left_px().right_px().bottom_px())
            .child(
                v_flex()
                    .id("welcome")
                    .absolute()
                    .size_full()
                    .p_8()
                    .items_center()
                    .justify_center()
                    .overflow_y_scroll()
                    .child(welcome),
            )
    }

    /// Zed's empty project panel, for files.
    pub(crate) fn empty_panel(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let open = Button::new("panel-open-files", "Open Local Files")
            .full_width()
            .key_binding(KeyBinding::for_action(&OpenFiles, cx))
            .on_click(cx.listener(|viewer, _, window, cx| {
                viewer.choose_files(&OpenFiles, window, cx);
            }));
        let recent = Button::new("panel-recent-files", "Open Recent File")
            .full_width()
            .on_click(cx.listener(|viewer, _, window, cx| {
                viewer.toggle_file_picker(&ToggleFilePicker, window, cx);
            }));
        let or = h_flex()
            .gap_2()
            .child(Divider::horizontal().color(DividerColor::Border))
            .child(Label::new("or").size(LabelSize::XSmall).color(Color::Muted))
            .child(Divider::horizontal().color(DividerColor::Border));
        v_flex()
            .debug_selector(|| "empty-panel".into())
            .size_full()
            .p_4()
            .items_center()
            .justify_center()
            .child(
                v_flex()
                    .w_48()
                    .max_w_full()
                    .gap_1()
                    .child(
                        div().text_center().mb_2().child(
                            Label::new("Choose one of the options below to see model details")
                                .size(LabelSize::Small)
                                .color(Color::Muted),
                        ),
                    )
                    .child(div().debug_selector(|| "panel-open".into()).child(open))
                    .child(or)
                    .child(div().debug_selector(|| "panel-recent".into()).child(recent)),
            )
    }
}
