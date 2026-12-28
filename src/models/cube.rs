//! The model shown without a file.

use super::{Model, Part, Vec3};

const COLOR: Vec3 = [0.59, 0.75, 0.9]; // RGB

impl Model {
    /// A cube centred on the origin.
    pub fn cube() -> Self {
        Self::new(vec![cube()], Vec::new(), None)
    }
}

pub(crate) fn cube() -> Part {
    let sign = |bit: usize| if bit == 0 { -1.0 } else { 1.0 };
    let mut corners = Vec::with_capacity(12);
    for axis in 0..3 {
        let (u, v) = (1 << ((axis + 1) % 3), 1 << ((axis + 2) % 3));
        for side in [0, 1 << axis] {
            let [a, b, c, d] = [side, side | u, side | u | v, side | v];
            corners.extend([[a, b, c], [a, c, d]]);
        }
    }
    Part {
        corners,
        // The bits of a vertex number choose its side on each axis.
        points: (0..8)
            .map(|n| std::array::from_fn(|axis| sign(n >> axis & 1)))
            .collect(),
        tint: COLOR,
        ..Part::default()
    }
}
