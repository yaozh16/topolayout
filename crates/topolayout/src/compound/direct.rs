//! Replace independent boundary detours with clear, face-to-face segments.
use super::*;
use crate::routing::{obstacles::Obstacles, path::facing};

struct Candidate {
    id: EdgeId,
    points: [Point; 2],
    area: Rect,
}

impl Candidate {
    fn new(tree: &Tree, g: &Graph, edge: &EdgeLayout) -> Option<Self> {
        let (u, v) = (edge.source, edge.target);
        if edge.points.len() <= 2 || tree.parent[u] == tree.parent[v] {
            return None;
        }
        let (a, b) = (tree.bounds[u], tree.bounds[v]);
        let sides = [facing(a, b), facing(b, a)];
        let vertical = matches!(sides[0], Side::Top | Side::Bottom);
        // The facing sides can share a line even when their centers differ.
        let (lo, hi) = if vertical {
            (a.x.max(b.x), a.right().min(b.right()))
        } else {
            (a.y.max(b.y), a.bottom().min(b.bottom()))
        };
        if lo >= hi {
            return None;
        }

        // A fixed contact selects the line. Only automatic contacts may slide.
        let [from, to] = g.ports.get(&edge.id).copied().unwrap_or_default();
        if from.is_some_and(|port| port.side != sides[0])
            || to.is_some_and(|port| port.side != sides[1])
        {
            return None;
        }
        let axis = |p: Point| if vertical { p.x } else { p.y };
        let center = |side, bounds| Port { side, offset: 0.5 }.point(bounds);
        let mut p = center(sides[0], a);
        let mut q = center(sides[1], b);
        if from.is_some() {
            p = edge.points[0];
        }
        if to.is_some() {
            q = *edge.points.last()?;
        }
        let line = match (from, to) {
            (Some(_), Some(_)) if axis(p) != axis(q) => return None,
            (Some(_), _) => axis(p),
            (_, Some(_)) => axis(q),
            _ => lo + (hi - lo) / 2.,
        };
        if vertical {
            p.x = line;
            q.x = line;
        } else {
            p.y = line;
            q.y = line;
        }
        (p != q && a.contains(p) && b.contains(q)).then_some(Self {
            id: edge.id,
            points: [p, q],
            // Include both whole nodes so the index finds every incident edge.
            area: a.union(b),
        })
    }

    // Keep parallel lanes and shared leaf contacts intact. A group gate
    // alone can be shared by otherwise independent paths.
    fn conflicts(&self, edge: &EdgeLayout, other: &EdgeLayout, opt: &LayoutOptions) -> bool {
        if (edge.source, edge.target) == (other.source, other.target)
            || (edge.source, edge.target) == (other.target, other.source)
        {
            return true;
        }
        let [a, b] = self.points;
        let contacts = |e: &EdgeLayout| {
            [
                (e.source, e.points[0]),
                (e.target, *e.points.last().unwrap()),
            ]
        };
        for ((node, old), p) in contacts(edge).into_iter().zip(self.points) {
            for (id, q) in contacts(other) {
                if node != id {
                    continue;
                }
                if opt.bundling == Bundling::Auto && old == q {
                    return true;
                }
                let gap = |point: Point| match a.x == b.x {
                    true if point.y == q.y => (point.x - q.x).abs(),
                    false if point.x == q.x => (point.y - q.y).abs(),
                    _ => f64::INFINITY,
                };
                // On a crowded face, allow a short gap only if it grows.
                let distance = gap(p);
                if distance < opt.port_spacing && distance <= gap(old) {
                    return true;
                }
            }
        }
        false
    }
}

#[derive(Clone, Copy)]
enum Obstacle {
    Item(usize),
    Edge(EdgeId),
}

pub(super) fn segment(a: Point, b: Point) -> Rect {
    Rect {
        x: a.x.min(b.x),
        y: a.y.min(b.y),
        width: (a.x - b.x).abs(),
        height: (a.y - b.y).abs(),
    }
}

impl Tree {
    fn candidates(&self, g: &Graph, edges: &[EdgeLayout]) -> Vec<Candidate> {
        // Only individual, ordinary scope links can give up their gates.
        let mut candidates = vec![];
        for s in &self.scopes {
            for &id in &s.links {
                if !s.direct.contains_key(&id)
                    && !s.branches.contains_key(&id)
                    && let Some(c) = Candidate::new(self, g, &edges[id])
                {
                    candidates.push(c);
                }
            }
        }
        candidates.sort_unstable_by_key(|c| c.id);
        candidates
    }

    fn obstacles(&self, edges: &[EdgeLayout], candidates: &[Candidate]) -> Obstacles<Obstacle> {
        // A small set of eligible paths may occupy only one corner of the canvas.
        let area = candidates
            .iter()
            .map(|c| c.area)
            .reduce(Rect::union)
            .unwrap();
        let mut items = Vec::new();
        let mut add = |bounds, item| {
            if area.intersects(bounds) {
                items.push((bounds, item));
            }
        };
        for (i, &r) in self.bounds[..self.root].iter().enumerate() {
            add(r, Obstacle::Item(i));
        }
        // Each box covers both versions. Querying the current points makes a
        // replacement visible immediately without rebuilding the tree.
        let mut next = candidates.iter().peekable();
        for edge in edges {
            let mut bounds = edge
                .points
                .windows(2)
                .map(|p| segment(p[0], p[1]))
                .reduce(Rect::union)
                .unwrap();
            if let Some(c) = next.next_if(|c| c.id == edge.id) {
                bounds = bounds.union(segment(c.points[0], c.points[1]));
            }
            add(bounds, Obstacle::Edge(edge.id));
        }
        Obstacles::indexed(items)
    }

    pub(super) fn straighten(&self, g: &Graph, opt: &LayoutOptions, edges: &mut [EdgeLayout]) {
        let candidates = self.candidates(g, edges);
        if candidates.is_empty() {
            return;
        }
        let index = self.obstacles(edges, &candidates);
        let mut allowed = vec![None; self.root];
        for c in candidates {
            let edge = &edges[c.id];
            // Mark only the two ancestor chains, reusing the marks across edges.
            for mut i in [edge.source, edge.target] {
                while i != self.root {
                    allowed[i] = Some(c.id);
                    i = self.parent[i];
                }
            }
            let [a, b] = c.points;
            let line = segment(a, b);
            let clear = index.clear_except(
                |r| c.area.intersects(r),
                |r, item| match item {
                    Obstacle::Item(i) => allowed[i] == Some(c.id) || !r.crosses(a, b),
                    Obstacle::Edge(id) if id == c.id => true,
                    Obstacle::Edge(id) => {
                        let other = &edges[id];
                        !c.conflicts(edge, other, opt)
                            && other
                                .points
                                .windows(2)
                                .all(|p| !segment(p[0], p[1]).intersects(line))
                    }
                },
            );
            if clear {
                let path = &mut edges[c.id].points;
                path.clear();
                path.extend(c.points);
            }
        }
    }
}
