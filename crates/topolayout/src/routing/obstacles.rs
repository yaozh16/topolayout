//! Search nearby rectangles and runs before moving ink off an orthogonal line.
use super::*;

#[derive(Default)]
pub(crate) struct Obstacles<T = usize> {
    items: Vec<(Rect, T)>,
    bounds: Vec<Rect>,
}

impl Obstacles {
    // Extra obstacles have indices so a jump can ignore its own crossing.
    pub(super) fn new(
        nodes: impl Iterator<Item = Rect>,
        extra: impl Iterator<Item = Rect>,
    ) -> Self {
        let mut items = Vec::new();
        items.extend(extra.enumerate().map(|(i, r)| (r, i)));
        items.extend(nodes.map(|b| (b, usize::MAX)));
        Self::indexed(items)
    }
    pub(super) fn clear(&self, area: Rect, ignore: &[usize]) -> bool {
        self.clear_except(|r| area.overlaps(r), |_, id| ignore.contains(&id))
    }
}

impl<T: Copy> Obstacles<T> {
    pub(crate) fn indexed(items: Vec<(Rect, T)>) -> Self {
        let mut index = Self {
            items,
            bounds: vec![],
        };
        // Store a balanced bounding box tree in preorder. Every subtree with
        // n leaves occupies exactly 2n-1 entries.
        if !index.items.is_empty() {
            Self::build(&mut index.items, &mut index.bounds);
        }
        index
    }
    fn build(items: &mut [(Rect, T)], bounds: &mut Vec<Rect>) {
        let mut x = f64::INFINITY;
        let mut y = f64::INFINITY;
        let mut right = 0f64;
        let mut bottom = 0f64;
        for &(b, _) in items.iter() {
            x = x.min(b.x);
            y = y.min(b.y);
            right = right.max(b.right());
            bottom = bottom.max(b.bottom());
        }
        let width = right - x;
        let height = bottom - y;
        bounds.push(Rect {
            x,
            y,
            width,
            height,
        });
        if items.len() > 1 {
            let mid = items.len() / 2;
            let center = |(b, _): &(Rect, T)| {
                if width > height {
                    b.x + b.width / 2.
                } else {
                    b.y + b.height / 2.
                }
            };
            items.select_nth_unstable_by(mid, |a, b| center(a).total_cmp(&center(b)));
            let (left, right) = items.split_at_mut(mid);
            Self::build(left, bounds);
            Self::build(right, bounds);
        }
    }
    // Prune entire subtrees with the query bounds before testing individual items.
    pub(crate) fn clear_except(
        &self,
        intersects: impl Fn(Rect) -> bool,
        mut ignore: impl FnMut(Rect, T) -> bool,
    ) -> bool {
        self.items.is_empty() || self.visit(0, 0, self.items.len(), &intersects, &mut ignore)
    }
    fn visit(
        &self,
        k: usize,
        first: usize,
        n: usize,
        intersects: &impl Fn(Rect) -> bool,
        ignore: &mut impl FnMut(Rect, T) -> bool,
    ) -> bool {
        if !intersects(self.bounds[k]) {
            return true;
        }
        if n == 1 {
            let (bounds, item) = self.items[first];
            return ignore(bounds, item);
        }
        let mid = n / 2;
        self.visit(k + 1, first, mid, intersects, ignore)
            && self.visit(k + 2 * mid, first + mid, n - mid, intersects, ignore)
    }
}
