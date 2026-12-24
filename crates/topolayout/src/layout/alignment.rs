//! Keep branches centered and route shortcuts alongside a single chain of nodes.
use super::*;
use std::cmp::Reverse;

impl Layers {
    // Work from the leaves inward. A parent with exclusive children can be
    // centered without pulling the children towards the parent's other neighbors.
    pub(super) fn center_branches(&mut self, offset: &[f64]) {
        for down in [true, false] {
            for rank in 0..self.rows.len() {
                let row = &self.rows[if down {
                    self.rows.len() - rank - 1
                } else {
                    rank
                }];
                for (i, &id) in row.iter().enumerate() {
                    let v = &self.vertices[id];
                    let children = v.neighbors(!down);
                    if children.len() < 2 || v.neighbors(down).len() > 1 {
                        continue;
                    }
                    let mut lo = f64::INFINITY;
                    let mut hi = f64::NEG_INFINITY;
                    for &child in children {
                        let c = &self.vertices[child];
                        if c.size.width == 0. || c.neighbors(down).len() != 1 {
                            lo = f64::INFINITY;
                            break;
                        }
                        lo = lo.min(c.x);
                        hi = hi.max(c.x);
                    }
                    if !lo.is_finite() {
                        continue;
                    }
                    // Keep the existing row order and minimum separations.
                    let mut x = lo * 0.5 + hi * 0.5;
                    if i > 0 {
                        let prev = row[i - 1];
                        x = x.max(self.vertices[prev].x + (offset[id] - offset[prev]));
                    }
                    if let Some(&next) = row.get(i + 1) {
                        x = x.min(self.vertices[next].x - (offset[next] - offset[id]));
                    }
                    self.vertices[id].x = x;
                }
            }
        }
    }

    // One real node per rank gives a unique straight path through all ranks.
    // The remaining edges are intervals along this path. Give interleaved
    // intervals opposite sides, and nested intervals inner and outer lanes.
    pub(super) fn place_spine(&mut self, n: usize, opt: &LayoutOptions) -> bool {
        if n != self.rows.len() || n == self.vertices.len() {
            return false;
        }
        let mut rank = vec![0; n];
        let mut half_width = Vec::with_capacity(n);
        for (r, row) in self.rows.iter().enumerate() {
            let mut real = row.iter().copied().filter(|&i| i < n);
            let Some(id) = real.next() else { return false };
            if real.next().is_some() || !self.vertices[id].loops.is_empty() {
                return false;
            }
            rank[id] = r;
            half_width.push(self.vertices[id].size.width / 2.);
        }
        let mut chords = vec![];
        let mut chain = vec![false; n - 1];
        for (i, link) in self.links.iter().enumerate() {
            let a = rank[link.chain[0]];
            if link.chain.len() == 2 {
                if chain[a] {
                    return false;
                }
                chain[a] = true;
            } else {
                let b = a + link.chain.len() - 1;
                chords.push((a, Reverse(b), i, 0));
            }
        }
        if chain.contains(&false) {
            return false;
        }

        // Earliest open end and number of open intervals at each rank gap.
        // Each traversal is bounded by the number of existing waypoints.
        let mut active = vec![[(usize::MAX, 0); 2]; n];
        chords.sort_unstable();
        for &mut (a, Reverse(b), i, ref mut side) in &mut chords {
            // Put outer returns and shortcuts leaving the first rank on the
            // right by default. Later shortcuts prefer the opposite side.
            let prefer = usize::from(self.links[i].reversed || a == 0);
            let score = |s: usize| {
                let (end, load) = active[a][s];
                (end < b, load, s != prefer)
            };
            *side = usize::from(score(1) < score(0));
            for gap in &mut active[a..b] {
                let (end, load) = &mut gap[*side];
                *end = (*end).min(b);
                *load += 1;
            }
        }

        let mut lanes = vec![[0.; 2]; n];
        let mut left = half_width.iter().copied().fold(0., f64::max);
        chords.sort_by_key(|&(a, Reverse(b), _, _)| b - a);
        for (a, Reverse(b), i, side) in chords {
            // Only intermediate rectangles obstruct a shortcut. A wide group
            // at either terminal can accept its lane directly on the boundary.
            let reach = half_width[a + 1..b]
                .iter()
                .copied()
                .chain(lanes[a..b].iter().map(|r| r[side]))
                .fold(0., f64::max)
                + opt.edge_spacing;
            for gap in &mut lanes[a..b] {
                gap[side] = reach;
            }
            let x = if side == 0 {
                left = left.max(reach);
                -reach
            } else {
                reach
            };
            let path = &self.links[i].chain;
            for &id in &path[1..path.len() - 1] {
                self.vertices[id].x = x;
            }
        }
        for v in &mut self.vertices {
            v.x += left;
        }
        true
    }
}
