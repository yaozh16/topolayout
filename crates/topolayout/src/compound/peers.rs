//! Place reciprocal sibling groups on one rank and nest their shared links.
use super::*;
use crate::graph::Component;
use std::collections::BTreeMap;

// Work across the flow on x. The original direction still determines which
// shared terminals belong above the pair and which belong below it.
fn sideways(dir: Direction) -> bool {
    matches!(dir, Direction::LeftToRight | Direction::RightToLeft)
}

pub(super) fn axes(mut b: Rect, transpose: bool) -> Rect {
    if transpose {
        std::mem::swap(&mut b.x, &mut b.y);
        std::mem::swap(&mut b.width, &mut b.height);
    }
    b
}

pub(super) enum Route {
    Across(f64),
    Elbow { from_group: bool },
}

impl Route {
    // Read the final rectangles after packing, including all ancestor offsets.
    pub(super) fn points(&self, from: Rect, to: Rect, dir: Direction) -> Vec<Point> {
        let swap = sideways(dir);
        let point = |x, y| {
            if swap {
                Point { x: y, y: x }
            } else {
                Point { x, y }
            }
        };
        let (a, b) = (axes(from, swap), axes(to, swap));
        match *self {
            Self::Across(fraction) => {
                let start = a.y.max(b.y);
                let y = start + a.height.min(b.height) * fraction;
                if a.x < b.x {
                    vec![point(a.right(), y), point(b.x, y)]
                } else {
                    vec![point(a.x, y), point(b.right(), y)]
                }
            }
            Self::Elbow { from_group } => {
                let (leaf, end) = if from_group { (a, b) } else { (b, a) };
                let x = leaf.x + leaf.width / 2.;
                let y = end.y + end.height / 2.;
                let start = if y < leaf.y { leaf.y } else { leaf.bottom() };
                let finish = if x < end.x { end.x } else { end.right() };
                let mut path = vec![point(x, start), point(x, y), point(finish, y)];
                if !from_group {
                    path.reverse();
                }
                path
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Plan {
    pub groups: Vec<(usize, f64, bool)>,
    pub routes: BTreeMap<EdgeId, Route>,
}

// Each terminal has one link to each group, with the same direction.
struct Terminal {
    id: usize,
    from_group: bool,
    links: [Option<(EdgeId, usize)>; 2],
}

struct Pair {
    groups: [usize; 2],
    contacts: [usize; 2],
    lanes: Vec<(EdgeId, Option<f64>)>,
    terminals: Vec<Terminal>,
}

impl Pair {
    fn find(t: &Tree, s: &Scope, g: &Graph, c: &Component, dir: Direction) -> Option<Self> {
        let mut groups = c.nodes.iter().copied().filter(|&i| s.items[i] >= t.n);
        let groups = match (groups.next(), groups.next(), groups.next()) {
            (Some(a), Some(b), None) => [a, b],
            _ => return None,
        };
        let mut lanes = vec![];
        let mut directions = [false; 2];
        let mut contacts = None;
        let mut ends = BTreeMap::new();
        let facing = if sideways(dir) {
            [Side::Bottom, Side::Top]
        } else {
            [Side::Right, Side::Left]
        };
        for &i in &c.edges {
            let id = s.links[i];
            // A projected trunk may represent several different leaf contacts.
            if s.branches.contains_key(&id) {
                return None;
            }
            let (a, b) = s.graph.edges[i];
            let (u, v) = g.edges[id];
            // Peer lanes join leaves through two frames. A frame endpoint
            // already has its own contact in the parent scope.
            if u >= t.n || v >= t.n {
                return None;
            }
            match (s.items[a] >= t.n, s.items[b] >= t.n) {
                (true, true) => {
                    let side = usize::from(a == groups[1]);
                    let pair = if side == 0 { [u, v] } else { [v, u] };
                    if contacts.replace(pair).is_some_and(|old| old != pair) {
                        return None;
                    }
                    directions[side] = true;
                    // Both ends of a straight lane must face each other at one level.
                    let [from, to] = g.ports.get(&id).copied().unwrap_or_default();
                    if from.is_some_and(|p| p.side != facing[side])
                        || to.is_some_and(|p| p.side != facing[1 - side])
                        || from.zip(to).is_some_and(|(a, b)| a.offset != b.offset)
                    {
                        return None;
                    }
                    lanes.push((id, from.or(to).map(|p| p.offset)));
                }
                (false, false) => return None,
                (from_group, _) => {
                    if g.ports.contains_key(&id) {
                        return None;
                    }
                    let (group, leaf, end) = if from_group { (a, u, b) } else { (b, v, a) };
                    let side = usize::from(group == groups[1]);
                    let terminal = ends.entry(end).or_insert(Terminal {
                        id: end,
                        from_group,
                        links: [None; 2],
                    });
                    if terminal.from_group != from_group
                        || terminal.links[side].replace((id, leaf)).is_some()
                    {
                        return None;
                    }
                }
            }
        }
        if !directions.into_iter().all(|d| d) {
            return None;
        }
        if ends.values().any(|end| end.links.contains(&None)) {
            return None;
        }
        Some(Self {
            groups,
            contacts: contacts?,
            lanes,
            terminals: ends.into_values().collect(),
        })
    }

    // Leave pins and any rules that would move a planned frame or terminal
    // to the ordinary layered solver.
    fn gap(&self, graph: &Graph, faces: &[Face<'_>; 2], opt: &LayoutOptions) -> Option<f64> {
        let (across, flow) = if sideways(opt.direction) {
            (Axis::Y, Axis::X)
        } else {
            (Axis::X, Axis::Y)
        };
        let center = |r: Rect| r.y + r.height / 2.;
        let mut gap = opt.node_spacing;
        for rule in &graph.rules {
            match rule.kind {
                Constraint::Order(axis) if axis == across && rule.items == self.groups => {
                    if axis == Axis::Y {
                        gap = gap.max(opt.rank_spacing);
                    }
                }
                Constraint::Align(axis)
                    if axis == flow
                        && rule.items.iter().all(|i| self.groups.contains(i))
                        && center(faces[0].frame) == center(faces[1].frame) => {}
                _ => return None,
            }
        }
        Some(gap)
    }

    // Locate each straight lane on the common span of the two facing contacts.
    fn channels(&self, heights: [f64; 2], spacing: f64) -> Option<Vec<(EdgeId, Route)>> {
        let span = heights[0].min(heights[1]);
        let pitch = (spacing / span).min(1. / (self.lanes.len() + 1) as f64);
        let mid = (self.lanes.len() - 1) as f64 / 2.;
        // Reserve the nearest lane for each fixed port before assigning free
        // ports. Reversing the input edges must not crowd a fixed contact.
        let mut taken = vec![false; self.lanes.len()];
        for fraction in self.lanes.iter().filter_map(|&(_, fixed)| fixed) {
            let nearest = (mid + (fraction - 0.5) / pitch).round() as usize;
            let slot = nearest.min(taken.len() - 1);
            if heights[0] != heights[1] || taken[slot] {
                return None;
            }
            taken[slot] = true;
        }
        let mut free = (0..taken.len())
            .filter(|&i| !taken[i])
            .map(|i| 0.5 + (i as f64 - mid) * pitch);
        self.lanes
            .iter()
            .map(|&(id, fixed)| {
                let fraction = fixed.or_else(|| free.next())?;
                Some((id, Route::Across(fraction)))
            })
            .collect()
    }
}

struct Face<'a> {
    scope: &'a Scope,
    frame: Rect,
    padding: f64,
    swap: bool,
    mirror: bool,
}

impl Face<'_> {
    fn child(&self, i: usize) -> Rect {
        let width = axes(self.frame, self.swap).width;
        let origin = self.scope.content_offset(width, self.padding, false);
        let mut r = self.scope.drawing.nodes[i].bounds;
        if self.mirror {
            if self.swap {
                r.y = self.scope.drawing.height - r.bottom();
            } else {
                r.x = self.scope.drawing.width - r.right();
            }
        }
        r.x += origin.x;
        r.y += origin.y;
        axes(r, self.swap)
    }

    // A straight exit must clear every other child, including nested frames.
    fn exposed(&self, i: usize, side: Side) -> bool {
        let r = self.child(i);
        (0..self.scope.items.len()).filter(|&j| j != i).all(|j| {
            let b = self.child(j);
            let x = r.x + r.width / 2.;
            match side {
                Side::Left => b.x >= r.x || b.bottom() <= r.y || b.y >= r.bottom(),
                Side::Right => b.right() <= r.right() || b.bottom() <= r.y || b.y >= r.bottom(),
                Side::Top => b.y >= r.y || b.right() <= x || b.x >= x,
                Side::Bottom => b.bottom() <= r.bottom() || b.right() <= x || b.x >= x,
            }
        })
    }
}

impl Plan {
    pub(super) fn place(
        &mut self,
        t: &Tree,
        s: &Scope,
        g: &Graph,
        opt: &LayoutOptions,
        c: &Component,
        out: &mut LayoutResult,
    ) -> bool {
        Pair::find(t, s, g, c, opt.direction)
            .and_then(|pair| self.arrange(t, s, pair, opt, out))
            .is_some()
    }

    fn arrange(
        &mut self,
        t: &Tree,
        s: &Scope,
        pair: Pair,
        opt: &LayoutOptions,
        out: &mut LayoutResult,
    ) -> Option<()> {
        let swap = sideways(opt.direction);
        let reversed = matches!(
            opt.direction,
            Direction::BottomToTop | Direction::RightToLeft
        );
        let ids = pair.groups.map(|i| s.items[i]);
        let direct = pair.lanes.len() + pair.terminals.len();
        // Give both frames the clearance required by the busier side.
        let scopes = ids.map(|id| &t.scopes[id - t.n]);
        let padding = scopes
            .into_iter()
            .map(|s| s.boundary.padding(opt, direct))
            .fold(0., f64::max);
        let mut faces = scopes.map(|scope| {
            let frame = scope.frame(padding);
            Face {
                scope,
                frame: axes(frame, swap),
                padding,
                swap,
                mirror: false,
            }
        });
        let mut centers = [0.; 2];
        let mut heights = [0.; 2];
        for (k, f) in faces.iter_mut().enumerate() {
            let leaf = pair.contacts[k];
            if t.parent[leaf] != ids[k] {
                return None;
            }
            let i = t.local[leaf];
            let r = f.child(i);
            f.mirror = f.scope.graph.rules.is_empty()
                && f.scope.graph.ports.is_empty()
                && if k == 0 {
                    r.right() < f.frame.width - r.x
                } else {
                    r.x > f.frame.width - r.right()
                };
            if !f.exposed(i, if k == 0 { Side::Right } else { Side::Left }) {
                return None;
            }
            centers[k] = r.y + r.height / 2.;
            heights[k] = r.height;
        }
        // Align the contacts even when group heights differ.
        let level = centers[0].max(centers[1]);
        for (f, center) in faces.iter_mut().zip(centers) {
            f.frame.y = level - center;
        }
        let mut half_gap = pair.gap(&s.graph, &faces, opt)? / 2.;
        let routes = pair.channels(heights, opt.port_spacing)?;
        let mut bottom = faces[0].frame.bottom().max(faces[1].frame.bottom());
        let mut top = 0.;

        // Inner contacts reach the nearest shared terminal. Both sides must
        // agree on that order or the two sets of elbows would cross.
        let mut ends = vec![];
        for end in pair.terminals {
            let below = end.from_group != reversed;
            let mut dist = [0.; 2];
            for (k, f) in faces.iter().enumerate() {
                let (_, leaf) = end.links[k]?;
                if t.parent[leaf] != ids[k] {
                    return None;
                }
                let i = t.local[leaf];
                if !f.exposed(i, if below { Side::Bottom } else { Side::Top }) {
                    return None;
                }
                let r = f.child(i);
                let center = r.x + r.width / 2.;
                dist[k] = if k == 0 {
                    f.frame.width - center
                } else {
                    center
                };
            }
            // Widen the aisle for a shared box that would block a vertical leg.
            let width = axes(out.nodes[end.id].bounds, swap).width;
            half_gap = half_gap.max(width / 2. + opt.edge_spacing - dist[0].min(dist[1]));
            ends.push((below, dist, end));
        }
        let axis = faces[0].frame.width + half_gap;
        faces[1].frame.x = axis + half_gap;
        ends.sort_by(|a, b| a.1[0].total_cmp(&b.1[0]));
        let mut prev = [[0.; 2]; 2];
        let mut items = vec![];
        for (below, dist, end) in &ends {
            let last = &mut prev[usize::from(*below)];
            let mut r = axes(out.nodes[end.id].bounds, swap);
            if (0..2).any(|k| dist[k] <= last[k]) {
                return None;
            }
            // The group border already supplies part of the first rank gap.
            let pad = if last[0] == 0. { padding } else { 0. };
            let gap = (opt.rank_spacing - pad).max(opt.edge_spacing);
            *last = *dist;
            r.x = axis - r.width / 2.;
            if *below {
                r.y = bottom + gap;
                bottom = r.bottom();
            } else {
                top += r.height + gap;
                r.y = -top;
            }
            items.push((end.id, r));
        }

        // Commit only complete, unobstructed components. The ordinary layered
        // solver handles all others using the original child drawings.
        let mut start = if swap { out.height } else { out.width };
        if start > 0. {
            start += opt.node_spacing;
        }
        let width = start + faces[1].frame.right();
        let height = top + bottom;
        for (k, f) in faces.into_iter().enumerate() {
            self.groups.push((ids[k], f.padding, f.mirror));
            items.push((pair.groups[k], f.frame));
        }
        for (id, mut r) in items {
            r.x += start;
            r.y += top;
            out.nodes[id].bounds = axes(r, swap);
        }
        if swap {
            out.height = width;
            out.width = out.width.max(height);
        } else {
            out.width = width;
            out.height = out.height.max(height);
        }
        self.routes.extend(routes);
        for (_, _, end) in ends {
            for (id, _) in end.links.into_iter().flatten() {
                self.routes.insert(
                    id,
                    Route::Elbow {
                        from_group: end.from_group,
                    },
                );
            }
        }
        Some(())
    }
}
