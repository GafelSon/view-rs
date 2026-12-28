//! The blueprint's card: one drawing at a time, chosen by its tab. Choosing one,
//! or a click on the drawing, turns the canvas to that view.

use gpui::{AnyElement, ImageSource, ObjectFit, StyledImage as _, img, rgb};
use ui::prelude::*;

use crate::app::{VIEWS, Viewer};

/// The colour of the drawings' paper, so the room beside one matches it.
const PAPER: u32 = 0x183e6b;
/// The most the drawing takes of the panel's height.
const HEIGHT: f32 = 280.0;

impl Viewer {
    /// `None` unless its extension is installed and a model is loaded.
    pub(crate) fn blueprint_card(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let drawings = self.drawings.as_ref()?;
        let [x, y, z] = self.current_model()?.extent();
        let shown = self.blueprint_view;
        let image = drawings.images.get(shown)?.clone();
        // What each view shows across and upwards.
        let [width, height] = [[x, y], [z, y], [x, z]][shown];
        let tabs = VIEWS.iter().enumerate().map(|(index, &(name, _))| {
            let id = format!("view-{name}");
            let tab = Button::new(SharedString::from(id.clone()), name)
                .style(ButtonStyle::Subtle)
                .toggle_state(index == shown)
                .selected_style(ButtonStyle::Filled)
                .full_width()
                .on_click(cx.listener(move |viewer, _, _, cx| viewer.show_view(index, cx)));
            div().debug_selector(move || id).flex_1().child(tab)
        });
        let tabs = h_flex().gap_1().children(tabs);
        // The picture keeps its shape inside a frame of a set height, however
        // wide the panel is.
        let frame = div()
            .id("drawing")
            .debug_selector(|| "drawing".into())
            .w_full()
            .h(px(HEIGHT))
            .overflow_hidden()
            .rounded_md()
            .bg(rgb(PAPER))
            .cursor_pointer()
            .child(
                img(ImageSource::Render(image))
                    .size_full()
                    .object_fit(ObjectFit::Contain),
            )
            .on_click(cx.listener(move |viewer, _, _, cx| viewer.show_view(shown, cx)));
        let size = h_flex()
            .justify_between()
            .gap_2()
            .child(
                Label::new("Width × height")
                    .size(LabelSize::Small)
                    .color(Color::Muted),
            )
            .child(Label::new(format!("{width:.3} × {height:.3} m")).size(LabelSize::Small));
        let card = v_flex()
            .debug_selector(|| "blueprint".into())
            .gap_2()
            .child(tabs)
            .child(frame)
            .child(size);
        Some(card.into_any_element())
    }

    fn show_view(&mut self, index: usize, cx: &mut Context<Self>) {
        let (_, [yaw, pitch]) = VIEWS[index];
        self.blueprint_view = index;
        self.camera.look(yaw, pitch);
        self.camera.perspective = Some(false);
        cx.notify();
    }
}
