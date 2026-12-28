//! Geometry in screen coordinates, with open interiors for collision tests.
#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}
#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}
#[derive(Debug, PartialEq, Clone, Copy, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}
impl Rect {
    pub(crate) fn expanded(self, gap: f64) -> Rect {
        Rect {
            x: self.x - gap,
            y: self.y - gap,
            width: self.width + 2. * gap,
            height: self.height + 2. * gap,
        }
    }
    pub fn right(self) -> f64 {
        self.x + self.width
    }
    pub fn bottom(self) -> f64 {
        self.y + self.height
    }
    pub(crate) fn union(self, r: Self) -> Self {
        let x = self.x.min(r.x);
        let y = self.y.min(r.y);
        Self {
            x,
            y,
            width: self.right().max(r.right()) - x,
            height: self.bottom().max(r.bottom()) - y,
        }
    }
    // Closed intervals include collinear segments and touches at bends.
    pub(crate) fn intersects(self, r: Self) -> bool {
        self.x <= r.right() && r.x <= self.right() && self.y <= r.bottom() && r.y <= self.bottom()
    }
    pub fn overlaps(self, r: Self) -> bool {
        self.x < r.right() && r.x < self.right() && self.y < r.bottom() && r.y < self.bottom()
    }
    pub fn contains(self, p: Point) -> bool {
        p.x >= self.x && p.x <= self.right() && p.y >= self.y && p.y <= self.bottom()
    }
    /// Clip a segment against both open slabs. Touching a side is allowed.
    pub fn crosses(self, a: Point, b: Point) -> bool {
        let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
        for (start, end, min, max) in [
            (a.x, b.x, self.x, self.right()),
            (a.y, b.y, self.y, self.bottom()),
        ] {
            if start == end {
                if start <= min || start >= max {
                    return false;
                }
            } else {
                let u = (min - start) / (end - start);
                let v = (max - start) / (end - start);
                lo = lo.max(u.min(v));
                hi = hi.min(u.max(v));
            }
        }
        lo < hi
    }
}
