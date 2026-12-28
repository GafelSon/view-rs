//! The blueprint's card: one drawing at a time, chosen on an unfolded cube.
//! Choosing one, or a click on the drawing, turns the canvas to that view. The
//! drawing can take the whole window.

use std::sync::Arc;

use gpui::{AnyElement, ImageSource, ObjectFit, RenderImage, StyledImage as _, img, rgb};
use ui::{Tooltip, prelude::*};

use super::theme::{Look, NAV};
use crate::app::{VIEWS, Viewer};

/// The colour of the drawings' paper, so the room beside one matches it.
const PAPER: u32 = 0x183e6b;
/// The most the drawing takes of the panel's height.
const HEIGHT: f32 = 280.0;
/// A face of the cube in the picker.
const FACE: f32 = 40.0;
/// The unfolded cube, row by row: places in `VIEWS`.
const CUBE: [[Option<usize>; 4]; 3] = [
    [None, Some(4), None, None],
    [Some(3), Some(0), Some(1), Some(2)],
    [None, Some(5), None, None],
];

fn picture(image: Arc<RenderImage>) -> impl IntoElement {
    img(ImageSource::Render(image))
        .size_full()
        .object_fit(ObjectFit::Contain)
}

impl Viewer {
    /// `None` unless its extension is installed and a model is loaded.
    pub(crate) fn blueprint_card(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let shown = self.blueprint_view;
        let image = self.drawings.as_ref()?.images.get(shown)?.clone();
        let expand = IconButton::new("expand-blueprint", IconName::Maximize)
            .icon_size(IconSize::Small)
            .style(ButtonStyle::Filled)
            .aria_label("Expand")
            .tooltip(Tooltip::text("Expand"))
            .on_click(cx.listener(|viewer, _, _, cx| {
                viewer.blueprint_full = true;
                cx.notify();
            }));
        // The picture keeps its shape inside a frame of a set height, however
        // wide the panel is.
        let drawing = div()
            .id("drawing")
            .debug_selector(|| "drawing".into())
            .size_full()
            .cursor_pointer()
            .child(picture(image))
            .on_click(cx.listener(move |viewer, _, _, cx| viewer.show_view(shown, cx)));
        let frame = div()
            .relative()
            .w_full()
            .h(px(HEIGHT))
            .overflow_hidden()
            .rounded_md()
            .bg(rgb(PAPER))
            .child(drawing)
            .child(
                div()
                    .debug_selector(|| "expand-blueprint".into())
                    .absolute()
                    .top_1()
                    .right_1()
                    .occlude()
                    .child(expand),
            );
        let under = h_flex()
            .justify_between()
            .gap_2()
            .child(self.view_cube(cx)?)
            .child(self.view_size()?);
        let card = v_flex()
            .debug_selector(|| "blueprint".into())
            .gap_2()
            .child(frame)
            .child(under);
        Some(card.into_any_element())
    }

    /// The drawing with the whole window to itself.
    pub(crate) fn blueprint_page(&self, cx: &mut Context<Self>) -> Div {
        let large = self.drawings.as_ref().and_then(|d| d.large.as_ref());
        let close = IconButton::new("close-blueprint", IconName::Minimize)
            .icon_size(IconSize::Small)
            .aria_label("Close")
            .tooltip(Tooltip::text("Close (shift-escape)"))
            .on_click(cx.listener(|viewer, _, _, cx| {
                viewer.blueprint_full = false;
                cx.notify();
            }));
        let cube = self.view_cube(cx);
        let size = self.view_size();
        let colors = cx.theme().colors();
        let bar = h_flex()
            .h(NAV)
            .flex_none()
            .justify_between()
            .pl_3()
            .pr_1()
            .border_b_1()
            .border_color(colors.border)
            .bg(colors.tab_bar_background)
            .island_top()
            .child(Label::new("Blueprint").size(LabelSize::Small))
            .child(
                div()
                    .debug_selector(|| "close-blueprint".into())
                    .child(close),
            );
        let corner = || {
            div()
                .absolute()
                .bottom_3()
                .p_2()
                .rounded_md()
                .border_1()
                .border_color(colors.border)
                .bg(colors.elevated_surface_background)
        };
        let paper = div()
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .bg(rgb(PAPER))
            .island_bottom()
            .children(large.map(|(_, _, image)| picture(image.clone())))
            .children(cube.map(|cube| corner().left_3().child(cube)))
            .children(size.map(|size| corner().right_3().child(size)));
        v_flex()
            .debug_selector(|| "blueprint-full".into())
            .occlude()
            .island(cx)
            .child(bar)
            .child(paper)
    }

    /// The six views as the faces of an unfolded cube, each a small drawing.
    fn view_cube(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let drawings = self.drawings.as_ref()?;
        let colors = cx.theme().colors();
        let (chosen, edge) = (colors.text_accent, colors.border);
        let face = |index: usize| {
            let (name, _) = VIEWS[index];
            let id = format!("view-{name}");
            let selector = id.clone();
            let border = if index == self.blueprint_view {
                chosen
            } else {
                edge
            };
            div()
                .id(SharedString::from(id))
                .debug_selector(move || selector)
                .size(px(FACE))
                .flex_none()
                .overflow_hidden()
                .rounded_sm()
                .border_2()
                .border_color(border)
                .bg(rgb(PAPER))
                .cursor_pointer()
                .hover(move |style| style.border_color(chosen))
                .tooltip(Tooltip::text(name))
                .children(drawings.small.get(index).cloned().map(picture))
                .on_click(cx.listener(move |viewer, _, _, cx| viewer.show_view(index, cx)))
        };
        let rows = CUBE.map(|row| {
            h_flex().gap_1().children(row.map(|place| match place {
                Some(index) => face(index).into_any_element(),
                None => div().size(px(FACE)).flex_none().into_any_element(),
            }))
        });
        Some(
            v_flex()
                .flex_none()
                .gap_1()
                .children(rows)
                .into_any_element(),
        )
    }

    /// The name of the view shown, and what it measures across and upwards.
    fn view_size(&self) -> Option<impl IntoElement + use<>> {
        let [x, y, z] = self.current_model()?.extent();
        let sizes = [[x, y], [z, y], [x, y], [z, y], [x, z], [x, z]];
        let [width, height] = sizes[self.blueprint_view];
        let size = v_flex()
            .items_end()
            .gap_1()
            .child(
                Label::new(VIEWS[self.blueprint_view].0)
                    .size(LabelSize::Small)
                    .color(Color::Muted),
            )
            .child(Label::new(format!("{width:.3} × {height:.3} m")).size(LabelSize::Small));
        Some(size)
    }

    fn show_view(&mut self, index: usize, cx: &mut Context<Self>) {
        let (_, [yaw, pitch]) = VIEWS[index];
        self.blueprint_view = index;
        self.camera.look(yaw, pitch);
        self.camera.perspective = Some(false);
        cx.notify();
    }
}
