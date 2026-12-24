//! Allocate the crossing lanes of each compound rectangle before measuring it.
use super::*;
use crate::routing::path::lead;
use std::collections::{BTreeMap, HashMap};

#[derive(Default)]
pub(super) struct Boundary {
    // All branches of one trunk use the same slot on their way through a box.
    lanes: BTreeMap<EdgeId, usize>,
    // Independent orthogonal routes need space for separate contacts and bends.
    pub(super) port_spacing: Option<f64>,
    traffic: Vec<(NodeId, bool)>,
}

impl Boundary {
    pub(super) fn register(&mut self, id: EdgeId, child: NodeId, incoming: bool) {
        self.traffic.push((child, incoming));
        let next = self.lanes.len();
        self.lanes.entry(id).or_insert(next);
    }
    // Direct exits need no turning space along the border.
    pub(super) fn padding(&self, spacing: f64, direct: usize) -> f64 {
        let turns = self.lanes.len() - direct;
        spacing * (1. + turns.min(8) as f64 * 0.5)
    }
    // Straight peer routes use their own contacts and need no boundary slots.
    pub(super) fn remove_direct(&mut self, routes: &BTreeMap<EdgeId, peers::Route>) {
        self.lanes.retain(|id, _| !routes.contains_key(id));
        for (index, slot) in self.lanes.values_mut().enumerate() {
            *slot = index;
        }
    }

    pub(super) fn single_lane(&self) -> bool {
        self.lanes.len() == 1
    }
    pub(super) fn between(&self, r: Rect, p: Point, id: EdgeId) -> Port {
        let mut side = Side::Top;
        let mut min = (p.y - r.y).abs();
        for (s, d) in [
            (Side::Bottom, r.bottom() - p.y),
            (Side::Left, p.x - r.x),
            (Side::Right, r.right() - p.x),
        ] {
            if d.abs() < min {
                min = d.abs();
                side = s
            }
        }
        let n = self.lanes.len();
        let idx = self.lanes[&id];
        Port {
            side,
            offset: (idx + 1) as f64 / (n + 1) as f64,
        }
    }
    // Local and cross-boundary links are routed at different levels. Give
    // each incoming lane its own interval and avoid occupied local contacts.
    pub(super) fn free_offset(
        &self,
        gate: Port,
        b: Rect,
        node: NodeId,
        drawing: &LayoutResult,
    ) -> f64 {
        let Some(spacing) = self.port_spacing else {
            return gate.offset;
        };
        let span = match gate.side {
            Side::Top | Side::Bottom => b.width,
            Side::Left | Side::Right => b.height,
        };
        let half = (0.5 / (self.lanes.len() + 1) as f64)
            .min(2. * spacing / span)
            .min(gate.offset)
            .min(1. - gate.offset);
        let mut start = gate.offset - half;
        let end = gate.offset + half;
        let mut used = vec![];
        let face = gate.point(b);
        for e in &drawing.edges {
            for (id, p) in [(e.source, e.points.first()), (e.target, e.points.last())] {
                if id != node {
                    continue;
                }
                let Some(p) = p else { continue };
                let t = match gate.side {
                    Side::Top | Side::Bottom if (face.y - p.y).abs() < 1e-6 => {
                        (p.x - b.x) / b.width
                    }
                    Side::Left | Side::Right if (face.x - p.x).abs() < 1e-6 => {
                        (p.y - b.y) / b.height
                    }
                    _ => continue,
                };
                if t > start && t < end {
                    used.push(t)
                }
            }
        }
        if used.is_empty() {
            return gate.offset;
        }
        used.sort_by(f64::total_cmp);
        let mut largest = 0.;
        let mut offset = gate.offset;
        for stop in used.into_iter().chain([end]) {
            if stop - start > largest {
                largest = stop - start;
                offset = (start + stop) * 0.5;
            }
            start = stop;
        }
        offset
    }

    // The first bend lies in the empty border. Try the central aisle first,
    // then a grid route around children when a direct branch is obstructed.
    pub(super) fn branch(
        &self,
        entry: Point,
        exit: Point,
        port: Port,
        pad: f64,
        boxes: &[Rect],
    ) -> Option<Vec<Point>> {
        let a = lead(entry, port.side, -pad * port.offset);
        let b = match port.side {
            Side::Top | Side::Bottom => Point { x: exit.x, ..a },
            Side::Left | Side::Right => Point { y: exit.y, ..a },
        };
        if !boxes
            .iter()
            .any(|r| r.crosses(entry, a) || r.crosses(a, b) || r.crosses(b, exit))
        {
            return Some(vec![entry, a, b, exit]);
        }
        // Independent detours need distinct tracks around the same obstacle.
        // Preserve a perpendicular approach to the card at the end of the path.
        if let Some(spacing) = self.port_spacing {
            let d = (pad * 0.75).min(2. * spacing) * port.offset;
            let padded: Vec<_> = boxes
                .iter()
                .map(|b| Rect {
                    x: b.x - d,
                    y: b.y - d,
                    width: b.width + 2. * d,
                    height: b.height + 2. * d,
                })
                .collect();
            // Start inside the frame so a turn cannot follow its border.
            let start = lead(entry, port.side, -(pad - d) * 0.5);
            // Leave the end just outside the inflated box, even after rounding.
            let finish = lead(exit, port.side, d * 1.01);
            if !boxes
                .iter()
                .any(|r| r.crosses(entry, start) || r.crosses(exit, finish))
                && let Some(mut path) = connect(start, finish, &padded)
            {
                path.insert(0, entry);
                path.push(exit);
                return Some(path);
            }
        }
        connect(entry, exit, boxes)
    }
}

// Match projected links by one original endpoint. Distinct parallel records
// and explicit ports must retain independent contacts.
#[derive(Default)]
pub(super) struct Trunks {
    by_end: HashMap<(usize, usize, usize, usize), (EdgeId, usize)>,
    counts: HashMap<(usize, usize), usize>,
}
impl Trunks {
    pub(super) fn new(g: &Graph, enabled: bool) -> Self {
        let mut t = Self::default();
        if enabled {
            for &pair in &g.edges {
                *t.counts.entry(pair).or_default() += 1;
            }
        }
        t
    }
    pub(super) fn assign(&mut self, g: &Graph, id: usize, a: usize, b: usize) -> usize {
        let (src, dst) = g.edges[id];
        if (a, b) == (src, dst)
            || self.counts.get(&(src, dst)) != Some(&1)
            || g.ports.contains_key(&id)
        {
            return id;
        }
        let keys = [(a, b, 0, src), (a, b, 1, dst)];
        // A trunk that already fans out can only be reused by its source.
        for (side, k) in keys.iter().enumerate() {
            if let Some((leader, chosen)) = self.by_end.get(k).copied()
                && (chosen == side || chosen == 2)
            {
                let pair = g.edges[leader];
                for end in [(a, b, 0, pair.0), (a, b, 1, pair.1)] {
                    if let Some((key, chosen)) = self.by_end.get_mut(&end)
                        && *key == leader
                    {
                        *chosen = side;
                    }
                }
                return leader;
            }
        }
        for k in keys {
            self.by_end.entry(k).or_insert((id, 2));
        }
        id
    }
}

impl Scope {
    // An all-reciprocal scope has no preferred internal flow direction.
    // Mirror its local drawing when that shortens trips to external gates.
    pub(super) fn orient(&mut self, dir: Direction) {
        if self.boundary.traffic.is_empty()
            || self.graph.edges.is_empty()
            || !self.graph.rules.is_empty()
        {
            return;
        }
        let mut balance = HashMap::new();
        for &(a, b) in &self.graph.edges {
            *balance.entry((a, b)).or_insert(0isize) += 1;
            *balance.entry((b, a)).or_insert(0isize) -= 1;
        }
        if balance.values().any(|&n| n != 0) {
            return;
        }
        let side = matches!(dir, Direction::LeftToRight | Direction::RightToLeft);
        let forward = matches!(dir, Direction::TopToBottom | Direction::LeftToRight);
        let d = &mut self.drawing;
        let span = if side { d.width } else { d.height };
        let gain: f64 = self
            .boundary
            .traffic
            .iter()
            .map(|&(i, incoming)| {
                let b = d.nodes[i].bounds;
                let center = if side {
                    b.x + b.width / 2.
                } else {
                    b.y + b.height / 2.
                };
                if incoming == forward {
                    2. * center - span
                } else {
                    span - 2. * center
                }
            })
            .sum();
        if gain <= 0. {
            return;
        }
        self.mirror(side);
    }

    pub(super) fn mirror(&mut self, horizontal: bool) {
        let d = &mut self.drawing;
        let span = if horizontal { d.width } else { d.height };
        for n in &mut d.nodes {
            let b = &mut n.bounds;
            if horizontal {
                b.x = span - b.right()
            } else {
                b.y = span - b.bottom()
            }
        }
        for p in d.edges.iter_mut().flat_map(|e| &mut e.points) {
            if horizontal {
                p.x = span - p.x
            } else {
                p.y = span - p.y
            }
        }
    }
}
