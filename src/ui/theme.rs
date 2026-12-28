//! One look for every theme: a flat frame without lines, in the color of the
//! panels, and what the user works on is an island in it.

use ui::prelude::*;

/// The button and a gap on each side.
pub(crate) const RIBBON: Pixels = px(44.);
/// The canvas bar, a little lower than Zed's 32, and a ribbon item.
pub(crate) const NAV: Pixels = px(28.);

/// Between an island and the edge of the window or of a part without room of
/// its own.
pub(crate) const GAP: Pixels = px(8.);
const ROUND: Pixels = px(10.);

pub trait Look: Styled + Sized {
    /// Where the user works.
    fn island(self, cx: &App) -> Self {
        let colors = cx.theme().colors();
        self.bg(colors.editor_background)
            .rounded(ROUND)
            .border_1()
            .border_color(colors.border)
    }

    /// For a bar along the top of an island: GPUI does not cut it to the corners.
    fn island_top(self) -> Self {
        self.rounded_t(ROUND - px(1.))
    }

    /// The same for what fills the bottom of an island.
    fn island_bottom(self) -> Self {
        self.rounded_b(ROUND - px(1.))
    }
}

impl<T: Styled> Look for T {}
