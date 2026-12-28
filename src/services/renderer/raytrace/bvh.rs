//! Boxes within boxes around the triangles, so that a ray tries only those near it.

use crate::models::Vec3;

const LEAF: usize = 4; // triangles

pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] - b[i])
}

pub fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// A corner, the two sides from it, and where the triangle came from.
pub struct Face {
    pub a: Vec3,
    pub u: Vec3,
    pub v: Vec3,
    pub part: u32,
    pub triangle: u32,
}

impl Face {
    /// How far along the ray it is hit, and the weights of the other corners.
    fn hit(&self, from: Vec3, way: Vec3) -> Option<(f32, f32, f32)> {
        let p = cross(way, self.v);
        let det = dot(self.u, p);
        if det == 0.0 {
            return None;
        }
        let t = sub(from, self.a);
        let b = dot(t, p) / det;
        let q = cross(t, self.u);
        let c = dot(way, q) / det;
        (b >= 0.0 && c >= 0.0 && b + c <= 1.0).then(|| (dot(self.v, q) / det, b, c))
    }
}

struct Node {
    low: Vec3,
    high: Vec3,
    /// The first face of a leaf, or else `count` is zero and this is the second child.
    first: u32,
    count: u32,
}

pub struct Bvh {
    pub faces: Vec<Face>,
    nodes: Vec<Node>,
}

pub struct Hit {
    pub face: usize,
    pub far: f32,
    pub weights: Vec3,
}

impl Bvh {
    pub fn new(faces: Vec<Face>) -> Self {
        let mut bvh = Self {
            faces,
            nodes: Vec::new(),
        };
        if !bvh.faces.is_empty() {
            bvh.split(0, bvh.faces.len());
        }
        bvh
    }

    /// Adds the node of these faces, and those under it.
    fn split(&mut self, start: usize, end: usize) {
        let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
        for face in &self.faces[start..end] {
            for i in 0..3 {
                let corners = [face.a[i], face.a[i] + face.u[i], face.a[i] + face.v[i]];
                low[i] = corners.into_iter().fold(low[i], f32::min);
                high[i] = corners.into_iter().fold(high[i], f32::max);
            }
        }
        let at = self.nodes.len();
        self.nodes.push(Node {
            low,
            high,
            first: start as u32,
            count: (end - start) as u32,
        });
        if end - start <= LEAF {
            return;
        }
        // Halve along the longest side.
        let size = sub(high, low);
        let axis = (0..3)
            .max_by(|&a, &b| size[a].total_cmp(&size[b]))
            .unwrap_or(0);
        let middle = (end - start) / 2;
        let center = |f: &Face| 3.0 * f.a[axis] + f.u[axis] + f.v[axis];
        self.faces[start..end]
            .select_nth_unstable_by(middle, |a, b| center(a).total_cmp(&center(b)));
        self.split(start, start + middle);
        let second = self.nodes.len() as u32;
        self.split(start + middle, end);
        self.nodes[at].first = second;
        self.nodes[at].count = 0;
    }

    /// The nearest face hit before `limit`; with `any`, the first one found.
    pub fn hit(&self, from: Vec3, way: Vec3, limit: f32, any: bool) -> Option<Hit> {
        if self.nodes.is_empty() {
            return None;
        }
        let inverse = way.map(|w| 1.0 / w);
        let mut best: Option<Hit> = None;
        // Halving keeps the tree shallow, so this is always deep enough.
        let mut waiting = [0u32; 64];
        let mut count = 1;
        while count > 0 {
            count -= 1;
            let index = waiting[count] as usize;
            let node = &self.nodes[index];
            let (mut near, mut far) = (0.0_f32, best.as_ref().map_or(limit, |h| h.far));
            for i in 0..3 {
                let a = (node.low[i] - from[i]) * inverse[i];
                let b = (node.high[i] - from[i]) * inverse[i];
                near = near.max(a.min(b));
                far = far.min(a.max(b));
            }
            if near > far {
                continue;
            }
            if node.count == 0 {
                waiting[count] = node.first;
                waiting[count + 1] = index as u32 + 1;
                count += 2;
                continue;
            }
            let first = node.first as usize;
            let leaf = &self.faces[first..first + node.count as usize];
            for (face, found) in (first..).zip(leaf) {
                let Some((t, b, c)) = found.hit(from, way) else {
                    continue;
                };
                if t > 0.0 && t < best.as_ref().map_or(limit, |h| h.far) {
                    best = Some(Hit {
                        face,
                        far: t,
                        weights: [1.0 - b - c, b, c],
                    });
                    if any {
                        return best;
                    }
                }
            }
        }
        best
    }
}
