//! One side of a triangle, as the weight of the corner across from it.

/// The weight is `along * x + down * y + base`. It is zero on the side itself
/// and positive inside the triangle.
pub struct Edge {
    along: f64,
    down: f64,
    base: f64,
    /// Most that rounding can change the weight at any x, and for each y.
    slack: f64,
    slack_down: f64,
}

impl Edge {
    /// `far` is the largest distance along x that will be asked about.
    pub fn new(along: f64, down: f64, base: f64, far: f64) -> Self {
        let rounding = 8.0 * f64::from(f32::EPSILON);
        Self {
            along,
            down,
            base,
            slack: rounding * (1.0 + far * along.abs()),
            slack_down: rounding * down.abs(),
        }
    }

    /// The edge of the remaining corner, as the three weights add up to one.
    pub fn remaining(second: &Self, third: &Self) -> Self {
        Self {
            along: -(second.along + third.along),
            down: -(second.down + third.down),
            base: 1.0,
            slack: second.slack + third.slack,
            slack_down: second.slack_down + third.slack_down,
        }
    }

    /// Narrows `span` to where the weight can be positive at height `y`.
    pub fn narrow(&self, y: f64, [low, high]: [f64; 2]) -> [f64; 2] {
        // How far the weight at x = 0 is above zero, at most.
        let above = self.down * y + self.base + self.slack + self.slack_down * y.abs();
        let crossing = -above / self.along;
        if self.along > 0.0 {
            [low.max(crossing), high]
        } else if self.along < 0.0 {
            [low, high.min(crossing)]
        } else if above < 0.0 {
            [f64::INFINITY, f64::NEG_INFINITY] // nowhere
        } else {
            [low, high]
        }
    }
}
