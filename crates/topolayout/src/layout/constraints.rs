//! Resolve equal-center sets and minimum separations on each axis.
use crate::*;
use std::collections::VecDeque;

pub(super) fn grid(out: &mut LayoutResult, cols: usize, opt: &LayoutOptions) {
    let cols = cols.min(out.nodes.len()).max(1);
    let mut widths = vec![0_f64; cols];
    for (i, v) in out.nodes.iter().enumerate() {
        widths[i % cols] = widths[i % cols].max(v.bounds.width)
    }
    let mut y = 0.;
    for row in out.nodes.chunks_mut(cols) {
        let mut x = 0.;
        let h = row.iter().map(|v| v.bounds.height).fold(0., f64::max);
        for (v, &w) in row.iter_mut().zip(&widths) {
            v.bounds.x = x + (w - v.bounds.width) / 2.;
            v.bounds.y = y + (h - v.bounds.height) / 2.;
            x += w + opt.node_spacing;
        }
        y += h + opt.rank_spacing;
    }
}

// Move whole bands so aligned centers and the order of disjoint boxes survive.
// Only whitespace extending across the entire scope is available for reuse.
pub(super) fn compact(nodes: &mut [NodeLayout], g: &Graph, opt: &LayoutOptions, axis: Axis) {
    let interval = |r: Rect| match axis {
        Axis::X => (r.x, r.right()),
        Axis::Y => (r.y, r.bottom()),
    };
    let mut order: Vec<_> = (0..nodes.len()).collect();
    order.sort_unstable_by(|&a, &b| {
        interval(nodes[a].bounds)
            .0
            .total_cmp(&interval(nodes[b].bounds).0)
    });
    let mut band = vec![0; nodes.len()];
    let mut gaps = Vec::new();
    let mut end = 0_f64;
    for i in order {
        let (start, stop) = interval(nodes[i].bounds);
        if gaps.is_empty() || start > end {
            gaps.push(start - end);
        }
        band[i] = gaps.len() - 1;
        end = end.max(stop);
    }

    // The first gap is the old origin. Keep the requested spacing in every
    // other gap, including the minimum separation imposed by order rules.
    let mut target = vec![0_f64; gaps.len()];
    let sideways = matches!(
        opt.direction,
        Direction::LeftToRight | Direction::RightToLeft
    );
    let mut spacing = if sideways == (axis == Axis::X) {
        opt.rank_spacing
    } else {
        opt.node_spacing
    };
    if g.rules
        .iter()
        .any(|r| matches!(r.kind, Constraint::Order(a) if a == axis))
    {
        spacing = spacing.max(match axis {
            Axis::X => opt.node_spacing,
            Axis::Y => opt.rank_spacing,
        });
    }
    for (to, &from) in target.iter_mut().zip(&gaps).skip(1) {
        *to = from.min(spacing);
    }
    // A label can change direction after alignment. Reserve its new extent
    // between neighboring bands, leaving long detours to the label placer.
    for (&id, label) in &g.labels {
        let (a, b) = g.edges[id];
        if band[a].abs_diff(band[b]) != 1 {
            continue;
        }
        let side = crate::routing::path::facing(nodes[a].bounds, nodes[b].bounds);
        let horizontal = matches!(side, Side::Left | Side::Right);
        if horizontal != (axis == Axis::X) {
            continue;
        }
        let i = band[a].max(band[b]);
        target[i] = target[i].max(opt.label_span(label.size, horizontal));
    }

    // A tight label may use slack released elsewhere, but never grow the scope.
    let fits = target.iter().sum::<f64>() <= gaps.iter().sum::<f64>();
    let mut shift = 0.;
    for (from, to) in gaps.iter_mut().zip(target) {
        shift += if fits {
            *from - to
        } else {
            (*from - to).max(0.)
        };
        *from = shift;
    }
    for node in nodes {
        let offset = gaps[band[node.id]];
        match axis {
            Axis::X => node.bounds.x -= offset,
            Axis::Y => node.bounds.y -= offset,
        }
    }
}

// Overlapping equality rules form one set. Keep the first item's position
// as the reference when aligning centers.
fn linked_items<'a>(n: usize, rules: impl Iterator<Item = &'a Rule>) -> Vec<usize> {
    let mut root: Vec<_> = (0..n).collect();
    for r in rules {
        let leader = root[r.items[0]];
        for &i in &r.items[1..] {
            let old = root[i];
            if old != leader {
                for p in &mut root {
                    if *p == old {
                        *p = leader
                    }
                }
            }
        }
    }
    root
}

// Children have already been measured. Grow their frames before the parent
// assigns positions and routes, leaving the contents at their original size.
pub(crate) fn equalize_groups(graph: &mut Graph) {
    let mut rules = graph
        .rules
        .iter()
        .filter(|r| matches!(r.kind, Constraint::EqualSize))
        .peekable();
    if rules.peek().is_none() {
        return;
    }
    let root = linked_items(graph.sizes.len(), rules);
    for (i, &leader) in root.iter().enumerate() {
        let size = graph.sizes[i];
        let largest = &mut graph.sizes[leader];
        largest.width = largest.width.max(size.width);
        largest.height = largest.height.max(size.height);
    }
    for (i, &leader) in root.iter().enumerate() {
        graph.sizes[i] = graph.sizes[leader];
    }
}

struct Placement {
    root: Vec<usize>,
    center: Vec<f64>,
    half: Vec<f64>,
    fixed: Vec<bool>,
    after: Vec<Vec<(usize, f64)>>,
}
impl Placement {
    fn new(
        nodes: &[NodeLayout],
        axis: Axis,
        rules: &[Rule],
        gap: f64,
    ) -> Result<Self, LayoutError> {
        let n = nodes.len();
        let root = linked_items(
            n,
            rules
                .iter()
                .filter(|r| matches!(r.kind, Constraint::Align(a) if a == axis)),
        );
        let mut half = vec![0.; n];
        for v in nodes {
            half[v.id] = if axis == Axis::X {
                v.bounds.width
            } else {
                v.bounds.height
            } / 2.;
        }
        let mut after = vec![vec![]; n];
        let mut degree = vec![0; n];
        let mut fixed = vec![false; n];
        let mut limit = vec![f64::INFINITY; n];
        let mut center = vec![0_f64; n];
        let mut desired = vec![0.; n];
        for v in nodes {
            let id = root[v.id];
            center[id] = center[id].max(half[v.id]);
            if id == v.id {
                desired[id] = half[id]
                    + if axis == Axis::X {
                        v.bounds.x
                    } else {
                        v.bounds.y
                    }
            }
        }
        for r in rules {
            match r.kind {
                Constraint::Pin(p) => {
                    let i = r.items[0];
                    let k = root[i];
                    let value = half[i] + if axis == Axis::X { p.x } else { p.y };
                    if !value.is_finite() {
                        return Err(LayoutError::NumericOverflow);
                    }
                    if fixed[k] && limit[k] != value {
                        return Err(LayoutError::ConstraintConflict);
                    }
                    fixed[k] = true;
                    limit[k] = value;
                    desired[k] = value;
                }
                Constraint::Order(a) if a == axis => {
                    for w in r.items.windows(2) {
                        let (i, j) = (w[0], w[1]);
                        let distance = half[i] + half[j] + gap;
                        if !distance.is_finite() {
                            return Err(LayoutError::NumericOverflow);
                        }
                        after[root[i]].push((root[j], distance));
                        degree[root[j]] += 1;
                    }
                }
                _ => {}
            }
        }
        let mut queue: VecDeque<_> = (0..n).filter(|&i| degree[i] == 0).collect();
        let mut order = Vec::new();
        while let Some(i) = queue.pop_front() {
            order.push(i);
            for &(j, _) in &after[i] {
                degree[j] -= 1;
                if degree[j] == 0 {
                    queue.push_back(j)
                }
            }
        }
        if order.len() != n {
            return Err(LayoutError::ConstraintConflict);
        }
        // Propagate upper bounds backwards from anchored successors.
        for &i in order.iter().rev() {
            for &(j, d) in &after[i] {
                if fixed[i] && limit[i] + d > limit[j] {
                    return Err(LayoutError::ConstraintConflict);
                }
                limit[i] = limit[i].min(limit[j] - d);
            }
        }
        for i in order {
            if center[i] > limit[i] {
                return Err(LayoutError::ConstraintConflict);
            }
            center[i] = desired[i].clamp(center[i], limit[i]);
            for &(j, d) in &after[i] {
                center[j] = center[j].max(center[i] + d)
            }
        }
        Ok(Self {
            root,
            center,
            half,
            fixed,
            after,
        })
    }
    fn origin(&self, i: usize) -> f64 {
        self.center[self.root[i]] - self.half[i]
    }
    fn separate(&mut self, i: usize, j: usize, gap: f64) -> bool {
        let (a, b) = (self.root[i], self.root[j]);
        if a == b || self.fixed[b] {
            return false;
        }
        let mut trial = self.center.clone();
        trial[b] = trial[a] + self.half[i] + self.half[j] + gap;
        let mut queue = VecDeque::from([b]);
        while let Some(k) = queue.pop_front() {
            for &(l, d) in &self.after[k] {
                if trial[l] < trial[k] + d {
                    if l == a || self.fixed[l] {
                        return false;
                    }
                    trial[l] = trial[k] + d;
                    queue.push_back(l);
                }
            }
        }
        self.center = trial;
        true
    }
}
pub(super) fn apply(
    nodes: &mut [NodeLayout],
    rules: &[Rule],
    opt: &LayoutOptions,
) -> Result<bool, LayoutError> {
    if rules.is_empty() {
        return Ok(false);
    }
    let mut x = Placement::new(nodes, Axis::X, rules, opt.node_spacing)?;
    let mut y = Placement::new(nodes, Axis::Y, rules, opt.rank_spacing)?;
    // Resolve overlaps by shifting an unpinned set together with its successors.
    for _ in 0..=nodes.len().saturating_mul(2) {
        let mut changed = false;
        for j in 0..nodes.len() {
            for i in 0..j {
                if (x.center[x.root[i]] - x.center[x.root[j]]).abs() < x.half[i] + x.half[j]
                    && (y.center[y.root[i]] - y.center[y.root[j]]).abs() < y.half[i] + y.half[j]
                {
                    if !(x.separate(i, j, opt.node_spacing)
                        || x.separate(j, i, opt.node_spacing)
                        || y.separate(i, j, opt.rank_spacing)
                        || y.separate(j, i, opt.rank_spacing))
                    {
                        return Err(LayoutError::ConstraintConflict);
                    }
                    changed = true
                }
            }
        }
        if !changed {
            let mut moved = false;
            for v in nodes {
                moved |= v.bounds.x != x.origin(v.id) || v.bounds.y != y.origin(v.id);
                v.bounds.x = x.origin(v.id);
                v.bounds.y = y.origin(v.id)
            }
            return Ok(moved);
        }
    }
    Err(LayoutError::ConstraintConflict)
}
