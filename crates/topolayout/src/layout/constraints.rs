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
) -> Result<(), LayoutError> {
    if rules.is_empty() {
        return Ok(());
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
            for v in nodes {
                v.bounds.x = x.origin(v.id);
                v.bounds.y = y.origin(v.id)
            }
            return Ok(());
        }
    }
    Err(LayoutError::ConstraintConflict)
}
