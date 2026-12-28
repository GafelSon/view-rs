//! The textures' card.

use gpui::{AnyElement, ImageSource, ObjectFit, StyledImage as _, img};
use ui::prelude::*;

use crate::{app::Viewer, utils::file};

impl Viewer {
    /// `None` unless its extension is installed and a model is loaded.
    pub(crate) fn textures_card(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let thumbnails = self.thumbnails.as_ref()?;
        let model = self.current_model()?;
        let colors = cx.theme().colors();
        let tiles: Vec<_> = model
            .textures
            .iter()
            .zip(&thumbnails.images)
            .map(|(texture, image)| {
                let [width, height] = texture.size();
                let small =
                    |text: String| Label::new(text).size(LabelSize::XSmall).color(Color::Muted);
                v_flex()
                    .w(px(128.))
                    .gap_1()
                    .child(
                        img(ImageSource::Render(image.clone()))
                            .size(px(128.))
                            .rounded_md()
                            .bg(colors.element_background)
                            .object_fit(ObjectFit::Contain),
                    )
                    .child(Label::new(format!("{width} × {height}")).size(LabelSize::Small))
                    .child(small(file::size(texture.bytes())))
            })
            .collect();
        if tiles.is_empty() {
            let none = Label::new("This model has no textures.")
                .size(LabelSize::Small)
                .color(Color::Muted);
            return Some(none.into_any_element());
        }
        let text = if self.camera.plain {
            "Show textures"
        } else {
            "Hide textures"
        };
        let toggle = Button::new("toggle-textures", text)
            .style(ButtonStyle::Outlined)
            .full_width()
            .on_click(cx.listener(|viewer, _, _, cx| {
                viewer.camera.plain = !viewer.camera.plain;
                cx.notify();
            }));
        let card = v_flex()
            .debug_selector(|| "textures".into())
            .gap_2()
            .child(h_flex().flex_wrap().gap_2().children(tiles))
            .child(
                div()
                    .debug_selector(|| "toggle-textures".into())
                    .child(toggle),
            );
        Some(card.into_any_element())
    }
}
