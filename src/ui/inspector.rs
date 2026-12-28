//! The inspector's card: how large the model is, and what it is made of.

use gpui::AnyElement;
use ui::prelude::*;

use super::cards::row;
use crate::app::Viewer;

/// With a space between every three digits.
pub(crate) fn grouped(count: usize) -> String {
    let digits = count.to_string();
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(digit);
    }
    out
}

impl Viewer {
    /// `None` unless its extension is installed and a model is loaded.
    pub(crate) fn inspector_card(&self, _: &mut Context<Self>) -> Option<AnyElement> {
        if !self.inspector {
            return None;
        }
        let model = self.current_model()?;
        // Named as the compass names the axes: z points up.
        let [width, height, depth] = model.extent();
        let meters = |length: f32| format!("{length:.3} m");
        let card = v_flex()
            .debug_selector(|| "inspector".into())
            .gap_2()
            .child(row("Width (X)", meters(width)))
            .child(row("Depth (Y)", meters(depth)))
            .child(row("Height (Z)", meters(height)))
            .child(row("Triangles", grouped(model.triangles())))
            .child(row("Vertices", grouped(model.vertices())))
            .child(row("Parts", grouped(model.parts.len())))
            .child(row("Textures", grouped(model.textures.len())));
        Some(card.into_any_element())
    }
}
