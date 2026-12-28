//! Finds what is in view.

use std::ops::Range;

use super::projection::Projection;
use crate::models::{CLUSTER, Model, Part, Vec3};

/// Triangles in a row of one part, and the rows of the view they can touch.
pub struct Cluster<'a> {
    pub part: &'a Part,
    pub triangles: &'a [[u32; 3]],
    pub rows: Range<usize>,
}

/// The clusters in view, in drawing order, with the columns and rows around them.
pub struct Visible<'a> {
    pub clusters: Vec<Cluster<'a>>,
    pub columns: Range<usize>,
    pub rows: Range<usize>,
}

impl<'a> Visible<'a> {
    /// `None` if nothing is in view.
    pub fn find(
        model: &'a Model,
        projection: &Projection<impl Fn(Vec3) -> Vec3>,
        size: [usize; 2],
    ) -> Option<Self> {
        let mut clusters = Vec::new();
        let (mut columns, mut rows) = (size[0]..0, size[1]..0);
        for part in &model.parts {
            for (triangles, area) in part.corners.chunks(CLUSTER).zip(&part.boxes) {
                let [x, y] = projection.cover(area, size);
                if x.is_empty() || y.is_empty() {
                    continue;
                }
                columns = columns.start.min(x.start)..columns.end.max(x.end);
                rows = rows.start.min(y.start)..rows.end.max(y.end);
                clusters.push(Cluster {
                    part,
                    triangles,
                    rows: y,
                });
            }
        }
        (!clusters.is_empty()).then_some(Self {
            clusters,
            columns,
            rows,
        })
    }
}
