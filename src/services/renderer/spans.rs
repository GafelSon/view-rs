//! Finds the columns of a row that a triangle can cover, so that the pixels
//! beside it are not tested one by one. Never leaves out a covered pixel.

use std::ops::Range;

use super::{edge::Edge, triangle::Triangle};

/// Rows no wider than this are not narrowed: testing the pixels is cheaper.
const NARROW: usize = 4;

pub struct Spans {
    columns: Range<usize>,
    /// The first corner, from which the edges are measured.
    origin: [f64; 2],
    edges: [Edge; 3],
}

impl Spans {
    /// `columns` are those the whole triangle spans.
    pub fn new(triangle: &Triangle, columns: Range<usize>) -> Self {
        let [a, u, v] = [triangle.a, triangle.u, triangle.v].map(|p| p.map(f64::from));
        let area = f64::from(triangle.area);
        let far = (columns.start as f64 - a[0])
            .abs()
            .max((columns.end as f64 - a[0]).abs());
        let second = Edge::new(v[1] / area, -v[0] / area, 0.0, far);
        let third = Edge::new(-u[1] / area, u[0] / area, 0.0, far);
        Self {
            columns,
            origin: [a[0], a[1]],
            edges: [Edge::remaining(&second, &third), second, third],
        }
    }

    /// The columns to test in the row whose middle is at `y`.
    pub fn row(&self, y: f32) -> Range<usize> {
        if self.columns.len() <= NARROW {
            return self.columns.clone();
        }
        let y = f64::from(y) - self.origin[1];
        let mut span = [f64::NEG_INFINITY, f64::INFINITY];
        for edge in &self.edges {
            span = edge.narrow(y, span);
        }
        // Pixel centers are half a column in; one more column guards the edges.
        let low = (span[0] + self.origin[0] - 1.5).max(0.0) as usize;
        let high = (span[1] + self.origin[0] + 1.5).max(0.0) as usize;
        self.columns.start.max(low)..self.columns.end.min(high)
    }
}
