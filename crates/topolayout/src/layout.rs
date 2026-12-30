//! Stable layer ordering and horizontal placement, solved in top-down coordinates.
mod alignment;
mod arrange;
mod constraints;
#[cfg(any(feature = "json", feature = "render"))]
pub(crate) mod content;
pub(crate) mod tracks;
pub(crate) use constraints::equalize_groups;
pub(crate) mod incremental;
mod packing;
use crate::{
    graph::{self, Layers, Vertex},
    *,
};

fn empty(g: &Graph, opt: &LayoutOptions) -> LayoutResult {
    LayoutResult {
        options: *opt,
        jumps: vec![],
        groups: vec![],
        nodes: g
            .sizes
            .iter()
            .enumerate()
            .map(|(id, s)| NodeLayout {
                id,
                bounds: Rect {
                    width: s.width,
                    height: s.height,
                    ..Default::default()
                },
            })
            .collect(),
        edges: g
            .edges
            .iter()
            .enumerate()
            .map(|(id, &(source, target))| EdgeLayout {
                id,
                source,
                target,
                points: vec![],
                label: None,
            })
            .collect(),
        ..Default::default()
    }
}
pub(crate) fn solve(
    g: &Graph,
    opt: &LayoutOptions,
    custom: Option<&dyn LayoutAlgorithm>,
) -> Result<LayoutResult, LayoutError> {
    solve_with(g, opt, custom, |_, _| false, |_| true)
}

// A compound scope can use its measured child geometry to place a whole
// component. All components still share the same packing and constraints.
pub(crate) fn solve_with(
    g: &Graph,
    opt: &LayoutOptions,
    custom: Option<&dyn LayoutAlgorithm>,
    mut place_component: impl FnMut(&graph::Component, &mut LayoutResult) -> bool,
    direct: impl Fn(EdgeId) -> bool,
) -> Result<LayoutResult, LayoutError> {
    let sideways = matches!(
        opt.direction,
        Direction::LeftToRight | Direction::RightToLeft
    );
    let mut result = empty(g, opt);
    let arranged = g
        .rules
        .iter()
        .any(|r| matches!(r.kind, Constraint::Arrange(..)));
    let mut extent = Size::default();
    if arranged {
        extent = arrange::place(g, opt, custom, &mut result.nodes)?;
    } else if let Some(algo) = custom {
        let mut points = vec![Point::default(); g.sizes.len()];
        algo.place(&g.sizes, &g.edges, opt, &mut points)?;
        for (node, p) in result.nodes.iter_mut().zip(points) {
            if p.x < 0. || p.y < 0. || !p.x.is_finite() || !p.y.is_finite() {
                return Err(LayoutError::NumericOverflow);
            }
            node.bounds.x = p.x;
            node.bounds.y = p.y;
        }
    } else if let Algorithm::Grid { columns } = opt.algorithm {
        let (_, cells) = tracks::Tracks::grid(
            &g.sizes,
            columns.max(1),
            &GridGaps::default(),
            opt.node_spacing,
            opt.rank_spacing,
        );
        for (node, cell) in result.nodes.iter_mut().zip(cells) {
            node.bounds = cell;
        }
    } else {
        let mut index = vec![0; g.sizes.len()];
        let parts = graph::split(g);
        for c in &parts {
            if place_component(c, &mut result) {
                continue;
            }
            for (i, &v) in c.nodes.iter().enumerate() {
                index[v] = i
            }
            let mut layers = Layers::build(g, c, &index, sideways)?;
            let spine = layers.place_spine(c.nodes.len(), opt);
            if !spine {
                layers.sort_rows();
                layers.place(opt);
            }
            layers.route(g, opt, c, &mut result, spine)?;
        }
        packing::compact(&mut result, &parts, opt);
    }
    let placed = arranged || custom.is_some() || opt.algorithm != Algorithm::Layered;
    if placed || !g.rules.is_empty() || !g.ports.is_empty() {
        let moved = !arranged && constraints::apply(&mut result.nodes, &g.rules, opt, None)?;
        // Repurpose empty rows and columns before routing. Pins, custom
        // placements and grids retain their original coordinates.
        if moved && !placed && !g.rules.iter().any(|r| matches!(r.kind, Constraint::Pin(_))) {
            constraints::compact(&mut result.nodes, g, opt, Axis::X);
            constraints::compact(&mut result.nodes, g, opt, Axis::Y);
        }
        if result.nodes.iter().any(|node| {
            let b = node.bounds;
            !b.right().is_finite()
                || !b.bottom().is_finite()
                || b.right() <= b.x
                || b.bottom() <= b.y
        }) {
            return Err(LayoutError::NumericOverflow);
        }
        if custom.is_some()
            && result.nodes.iter().enumerate().any(|(i, v)| {
                result.nodes[..i]
                    .iter()
                    .any(|w| v.bounds.overlaps(w.bounds))
            })
        {
            return Err(LayoutError::ConstraintConflict);
        }
        // A satisfied alignment leaves the original layered routes intact.
        if placed || moved || !g.ports.is_empty() {
            routing::path::reroute(g, opt, &mut result, placed || moved, direct)?;
            result.width = result.width.max(extent.width);
            result.height = result.height.max(extent.height);
        }
    }
    if !result.width.is_finite() || !result.height.is_finite() {
        return Err(LayoutError::NumericOverflow);
    }
    Ok(result)
}

impl Vertex {
    fn neighbors(&self, down: bool) -> &[usize] {
        if down { &self.up } else { &self.down }
    }
}

impl Layers {
    // Slide consecutive waypoints into a common open column. The bounds
    // are recomputed after each path so later paths respect earlier ones.
    pub(crate) fn straighten(&mut self, opt: &LayoutOptions, contacts: &[[f64; 2]]) {
        let mut before = vec![None; self.vertices.len()];
        let mut after = before.clone();
        for row in &self.rows {
            for pair in row.windows(2) {
                after[pair[0]] = Some(pair[1]);
                before[pair[1]] = Some(pair[0]);
            }
        }
        for (edge, &[source, target]) in self.links.iter().zip(contacts) {
            let path = &edge.chain[1..edge.chain.len() - 1];
            let mut start = 0;
            while start < path.len() {
                // Contacts are already in component coordinates. A large edge
                // spacing must not push a free outer slot past the canvas.
                let (mut lo, mut hi) = (0_f64, f64::INFINITY);
                let mut end = start;
                let mut sum = 0.;
                for &id in &path[start..] {
                    let mut l = lo;
                    let mut h = hi;
                    if let Some(i) = before[id] {
                        let v = &self.vertices[i];
                        l = l.max(
                            v.x + v.size.width / 2. + (1 + v.loops.len()) as f64 * opt.edge_spacing,
                        )
                    }
                    if let Some(i) = after[id] {
                        let v = &self.vertices[i];
                        h = h.min(v.x - v.size.width / 2. - opt.edge_spacing)
                    }
                    if l > h {
                        break;
                    }
                    lo = l;
                    hi = h;
                    sum += self.vertices[id].x;
                    end += 1;
                }
                if end > start {
                    // Prefer a real contact over an average when the whole run
                    // fits. A single intermediate rank can save two bends too.
                    let mid = (sum / (end - start) as f64).clamp(lo, hi);
                    let x = match (
                        start == 0 && (lo..=hi).contains(&source),
                        end == path.len() && (lo..=hi).contains(&target),
                    ) {
                        (true, true) if (target - mid).abs() < (source - mid).abs() => target,
                        (true, _) => source,
                        (_, true) => target,
                        _ => mid,
                    };
                    for &id in &path[start..end] {
                        self.vertices[id].x = x
                    }
                }
                start = end.max(start + 1);
            }
        }
    }

    // Count inversions in adjacent layers using a Fenwick tree.
    // Insert each fan only after querying it, so shared sources do not cross.
    fn crossings(&self, pos: &[usize]) -> u64 {
        let mut sum = 0;
        let mut tree = vec![0u64; self.rows.iter().map(Vec::len).max().unwrap() + 1];
        for band in self.rows.windows(2) {
            let width = band[1].len();
            tree[..=width].fill(0);
            for &v in &band[0] {
                for &w in &self.vertices[v].down {
                    let mut i = width - pos[w] - 1;
                    while i > 0 {
                        sum += tree[i];
                        i &= i - 1
                    }
                }
                for &w in &self.vertices[v].down {
                    let mut i = width - pos[w];
                    while i <= width {
                        tree[i] += 1;
                        i += i & i.wrapping_neg()
                    }
                }
            }
        }
        sum
    }

    fn sort_rows(&mut self) {
        let mut pos = vec![0; self.vertices.len()];
        let mut key = vec![0.; pos.len()];
        let mut median = Vec::new();
        for row in &self.rows {
            for (i, &v) in row.iter().enumerate() {
                pos[v] = i
            }
        }
        let mut score = self.crossings(&pos);
        if score == 0 {
            return;
        }
        let mut best = self.rows.clone();
        for pass in 0..8 {
            let down = pass % 2 == 0;
            for j in 1..self.rows.len() {
                let r = if down { j } else { self.rows.len() - 1 - j };
                let row = &mut self.rows[r];
                for &v in row.iter() {
                    let adj = self.vertices[v].neighbors(down);
                    key[v] = if adj.is_empty() {
                        pos[v] as f64
                    } else if pass >= 4 && adj.len() > 2 {
                        median.clear();
                        median.extend(adj.iter().map(|&a| pos[a]));
                        median.sort_unstable();
                        let m = median.len() / 2;
                        (median[m] + median[(median.len() - 1) / 2]) as f64 / 2.
                    } else {
                        adj.iter().map(|&a| pos[a] as f64).sum::<f64>() / adj.len() as f64
                    }
                }
                row.sort_by(|&a, &b| key[a].total_cmp(&key[b]));
                for (i, &v) in row.iter().enumerate() {
                    pos[v] = i
                }
            }
            // Swap neighbors only when their shared boundary has fewer crossings.
            for row in &mut self.rows {
                for i in 1..row.len() {
                    let a = &self.vertices[row[i - 1]];
                    let b = &self.vertices[row[i]];
                    let mut gain = 0i64;
                    for (left, right) in [(&a.up, &b.up), (&a.down, &b.down)] {
                        if left.len().saturating_mul(right.len()) > 4096 {
                            gain = 0;
                            break;
                        }
                        for &l in left {
                            for &r in right {
                                gain += pos[l].cmp(&pos[r]) as i64
                            }
                        }
                    }
                    if gain > 0 {
                        row.swap(i - 1, i);
                        pos[row[i - 1]] = i - 1;
                        pos[row[i]] = i
                    }
                }
            }
            let current = self.crossings(&pos);
            if current < score {
                best.clone_from(&self.rows);
                score = current;
                if score == 0 {
                    break;
                }
            }
        }
        self.rows = best;
    }

    fn place(&mut self, opt: &LayoutOptions) {
        let mut offset = vec![0.; self.vertices.len()];
        for row in &self.rows {
            let mut right = 0.;
            for &id in row {
                let v = &self.vertices[id];
                let w = v.size.width.max(opt.edge_spacing);
                offset[id] = right + w / 2.;
                right += w + opt.node_spacing + v.loops.len() as f64 * opt.edge_spacing;
            }
            for &id in row {
                self.vertices[id].x = offset[id] - (right - opt.node_spacing) / 2.
            }
        }
        // Project neighbor averages onto ordered, non-overlapping positions.
        // Subtracting minimum offsets turns the constraint into monotone regression.
        let mut blocks: Vec<(usize, f64)> = vec![];
        for pass in 0..6 {
            for j in 0..self.rows.len() {
                let row = &self.rows[if pass % 2 == 0 {
                    j
                } else {
                    self.rows.len() - 1 - j
                }];
                if row.len() == 1 && self.rows.len() == 1 {
                    continue;
                }
                blocks.clear();
                for &id in row {
                    let v = &self.vertices[id];
                    let count = v.up.len() + v.down.len();
                    let ideal = if count == 0 {
                        v.x
                    } else if count >= 4 && (v.up.is_empty() || v.down.is_empty()) {
                        let (lo, hi) = v.up.iter().chain(&v.down).fold(
                            (f64::INFINITY, f64::NEG_INFINITY),
                            |(l, h), &i| {
                                let x = self.vertices[i].x;
                                (l.min(x), h.max(x))
                            },
                        );
                        lo * 0.5 + hi * 0.5
                    } else {
                        v.up.iter()
                            .chain(&v.down)
                            .map(|&a| self.vertices[a].x)
                            .sum::<f64>()
                            / count as f64
                    };
                    let mut shift = ideal - offset[id];
                    let mut len = 1;
                    while let Some(&(n, x)) = blocks.last() {
                        if x <= shift {
                            break;
                        }
                        blocks.pop();
                        shift = (x * n as f64 + shift * len as f64) / (n + len) as f64;
                        len += n
                    }
                    blocks.push((len, shift));
                }
                let mut start = 0;
                for &(n, x) in &blocks {
                    for &id in &row[start..start + n] {
                        self.vertices[id].x = x + offset[id]
                    }
                    start += n
                }
            }
        }
        self.center_branches(&offset);
        let min = self
            .vertices
            .iter()
            .map(|v| v.x - v.size.width / 2.)
            .fold(f64::INFINITY, f64::min);
        for v in &mut self.vertices {
            v.x -= min
        }
    }
}
