//! Compare complete orthogonal routes across sibling groups after expansion.
use super::{direct::segment, peers::axes, *};
use crate::routing::obstacles::Obstacles;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
struct Channel {
    vertical: bool,
    middle: f64,
    half: f64,
    frame: Rect,
}

impl Channel {
    // Work left-to-right or right-to-left in local axes. The middle track
    // is halfway between the two groups, independent of nesting depth.
    fn between(a: Rect, b: Rect, frame: Rect) -> Self {
        let vertical = a.x < b.right() && b.x < a.right();
        let (a, b) = (axes(a, vertical), axes(b, vertical));
        let (lo, hi) = if a.x < b.x {
            (a.right(), b.x)
        } else {
            (b.right(), a.x)
        };
        Self {
            vertical,
            middle: (lo + hi) / 2.,
            half: (hi - lo) / 2.,
            frame,
        }
    }

    fn point(self, x: f64, y: f64) -> Point {
        if self.vertical {
            Point { x: y, y: x }
        } else {
            Point { x, y }
        }
    }
}

#[derive(Clone, Copy)]
enum Obstacle {
    Item(usize),
    Link(EdgeId),
}

struct Search<'a> {
    edge: &'a EdgeLayout,
    ends: [Rect; 2],
    opt: &'a LayoutOptions,
    boxes: Vec<Rect>,
    links: Vec<&'a EdgeLayout>,
    channel: Channel,
    best: Vec<Point>,
    cost: f64,
}

impl Search<'_> {
    // A coincident run is a bundle only when both paths actually follow
    // the same branch from a common source or into a common destination.
    fn cost(&self, path: &[Point]) -> f64 {
        let spacing = self.opt.edge_spacing;
        let mut cost = (path.len() - 2) as f64 * spacing * 2.;
        // Compare distances between the same centers even when a candidate
        // changes faces on a wide card. Count a shared stretch only once.
        for (r, p) in self.ends.into_iter().zip([path[0], path[path.len() - 1]]) {
            cost += (p.x - (r.x + r.width / 2.)).abs() + (p.y - (r.y + r.height / 2.)).abs();
        }
        let mut shared_start = false;
        let mut shared_end = false;
        for (i, pair) in path.windows(2).enumerate() {
            let (a, b) = (pair[0], pair[1]);
            let line = segment(a, b);
            if self.boxes.iter().any(|r| r.crosses(a, b)) {
                return f64::INFINITY;
            }
            cost += line.width + line.height;
            let mut shared = 0_f64;
            for other in &self.links {
                let points = &other.points;
                let auto = self.opt.bundling == Bundling::Auto;
                let start = auto && self.edge.source == other.source && path[0] == points[0];
                let end = auto && self.edge.target == other.target && path.last() == points.last();
                for (j, p) in points.windows(2).enumerate() {
                    let run = segment(p[0], p[1]);
                    let parallel = (line.width == 0.) == (run.width == 0.);
                    if !parallel {
                        if line.intersects(run) {
                            if line.overlaps(run) {
                                cost += spacing * 4.;
                            } else if !start && !end {
                                return f64::INFINITY;
                            }
                        }
                        continue;
                    }
                    let (u, v) = (axes(line, line.width == 0.), axes(run, line.width == 0.));
                    let overlap = u.right().min(v.right()) - u.x.max(v.x);
                    if overlap > 0. && (u.y - v.y).abs() < spacing * 0.75 {
                        if (start && path[..=i] == points[..=j])
                            || (end && path[i + 1..] == points[j + 1..])
                        {
                            shared = shared.max(overlap);
                            shared_start |= start;
                            shared_end |= end;
                        } else {
                            return f64::INFINITY;
                        }
                    }
                }
            }
            cost -= shared.min(spacing * 4.) * 0.2;
        }
        // Avoid joining two buses at a crossing that would read as a fork.
        if shared_start && shared_end {
            return f64::INFINITY;
        }
        cost
    }

    fn consider(&mut self, points: &[Point], penalty: f64) {
        if points.iter().any(|&p| !self.channel.frame.contains(p)) {
            return;
        }
        let score = self.cost(points) + penalty;
        if score < self.cost {
            self.cost = score;
            self.best.clear();
            self.best.extend_from_slice(points);
        }
    }

    // Try facing contacts first. Where a sibling blocks either contact,
    // use the gap next to the card and turn onto its perpendicular face.
    fn search(&mut self) {
        let [source, target] = self.ends;
        let c = self.channel;
        let (a, b) = (axes(source, c.vertical), axes(target, c.vertical));
        let (left, right) = if a.x < b.x {
            (a.right(), b.x)
        } else {
            (a.x, b.right())
        };
        let spacing = self.opt.edge_spacing;
        let clearance = (self.opt.node_spacing / 2.).min(spacing * 1.5);
        let contact =
            |size: f64, index: f64| size / 2. + index * self.opt.port_spacing.min(size / 3.);
        let point = |x, y| c.point(x, y);
        self.cost = self.cost(&self.edge.points);
        for lane in [0., -1., 1., -2., 2., -3., 3.] {
            let offset: f64 = lane * spacing;
            if offset.abs() >= c.half {
                continue;
            }
            let x = c.middle + offset;
            for (i, j) in [
                (0., 0.),
                (0., -1.),
                (0., 1.),
                (-1., 0.),
                (1., 0.),
                (-1., 1.),
                (1., -1.),
            ] {
                let y = a.y + contact(a.height, i);
                let z = b.y + contact(b.height, j);
                let penalty = (i.abs() + j.abs()) * spacing + offset.abs() * 0.1;
                if y != z {
                    self.consider(
                        &[point(left, y), point(x, y), point(x, z), point(right, z)],
                        penalty,
                    );
                }
                for sign in [-1., 1.] {
                    let from = if sign < 0. { a.y } else { a.bottom() };
                    let to = if sign < 0. { b.y } else { b.bottom() };
                    let ax = a.x + contact(a.width, i);
                    let bx = b.x + contact(b.width, j);
                    let start = from + sign * clearance;
                    let finish = to + sign * clearance;
                    if (start - z).abs() >= clearance {
                        self.consider(
                            &[
                                point(ax, from),
                                point(ax, start),
                                point(x, start),
                                point(x, z),
                                point(right, z),
                            ],
                            penalty,
                        );
                    }
                    if (finish - y).abs() >= clearance {
                        self.consider(
                            &[
                                point(left, y),
                                point(x, y),
                                point(x, finish),
                                point(bx, finish),
                                point(bx, to),
                            ],
                            penalty,
                        );
                    }
                }
            }
        }
    }
}

impl Tree {
    pub(super) fn route_channels(
        &self,
        graph: &Graph,
        opt: &LayoutOptions,
        edges: &mut [EdgeLayout],
    ) {
        let mut jobs = vec![None; edges.len()];
        let mut pairs = BTreeMap::new();
        for (i, s) in self.scopes.iter().enumerate() {
            for (&leader, local) in s.links.iter().zip(&s.drawing.edges) {
                let (a, b) = (s.items[local.source], s.items[local.target]);
                if a < self.n || b < self.n || a == b || s.direct.contains_key(&leader) {
                    continue;
                }
                let channel =
                    Channel::between(self.bounds[a], self.bounds[b], self.bounds[self.n + i]);
                for id in std::iter::once(leader)
                    .chain(s.branches.get(&leader).into_iter().flatten().copied())
                {
                    let e = &edges[id];
                    let (u, v) = (e.source, e.target);
                    // Leave fixed ports, reciprocal links and parallel lanes
                    // to their original allocator.
                    if let Some(prev) = pairs.insert((u.min(v), u.max(v)), id) {
                        jobs[prev] = None;
                    } else if u < self.n
                        && v < self.n
                        && !graph.ports.contains_key(&id)
                        && e.points.len() > 3
                    {
                        jobs[id] = Some(channel);
                    }
                }
            }
        }
        if jobs.iter().all(Option::is_none) {
            return;
        }
        let clearance = (opt.node_spacing / 3.).min(opt.edge_spacing * 0.75);
        // Index the envelope of old and proposed paths once. Each search
        // consults only the nearby rectangles and already allocated runs.
        let area = |e: &EdgeLayout| {
            self.bounds[e.source]
                .union(self.bounds[e.target])
                .expanded(2. * opt.edge_spacing)
        };
        let mut items: Vec<_> = self.bounds[..self.root]
            .iter()
            .enumerate()
            .map(|(i, &r)| (r, Obstacle::Item(i)))
            .collect();
        for e in edges.iter() {
            let bounds = e
                .points
                .windows(2)
                .fold(area(e), |b, p| b.union(segment(p[0], p[1])));
            items.push((bounds, Obstacle::Link(e.id)));
        }
        let index = Obstacles::indexed(items);
        for (id, &job) in jobs.iter().enumerate() {
            let Some(channel) = job else { continue };
            let edge = &edges[id];
            let (a, b) = (self.bounds[edge.source], self.bounds[edge.target]);
            let mut search = Search {
                edge,
                ends: [a, b],
                opt,
                boxes: vec![],
                links: vec![],
                channel,
                best: vec![],
                cost: f64::INFINITY,
            };
            let window = area(edge).expanded(opt.edge_spacing);
            index.clear_except(
                |r| r.intersects(window),
                |r, item| {
                    match item {
                        Obstacle::Item(i) if i == edge.source || i == edge.target => (),
                        Obstacle::Item(i) if i >= self.n && (r.overlaps(a) || r.overlaps(b)) => {
                            // Group captions occupy the top-left of an allowed frame.
                            let title = graph.groups.titles[i - self.n];
                            search.boxes.push(Rect {
                                width: r.width.min(title.width),
                                height: r.height.min(title.height),
                                ..r
                            });
                        }
                        Obstacle::Item(_) => search.boxes.push(r.expanded(clearance)),
                        Obstacle::Link(j) if j < id || jobs[j].is_none() => {
                            search.links.push(&edges[j])
                        }
                        _ => (),
                    }
                    true
                },
            );
            search.search();
            if !search.best.is_empty() {
                edges[id].points = search.best;
            }
        }
    }
}
