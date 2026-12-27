//! What the app costs, at the bottom of the window.

use gpui::{div, prelude::*};

use crate::app::Viewer;

impl Viewer {
    pub(crate) fn status_bar(&self) -> impl IntoElement + use<> {
        div().px_2().py_1().text_sm().child(self.status_line())
    }

    pub(crate) fn status_line(&self) -> String {
        let usage = self.usage.as_deref().unwrap_or("Measuring…");
        match self.drawing.time {
            Some(time) => format!("{usage}  ·  Draw {:.1} ms", time.as_secs_f64() * 1000.0),
            None => usage.to_string(),
        }
    }
}
