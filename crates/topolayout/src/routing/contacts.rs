//! Joint contacts for orthogonal edges between opposing faces in a placed scope.
use super::{
    obstacles::Obstacles,
    path::{conflicts, facing},
};
use crate::*;
use std::collections::BTreeMap;

struct Channel {
    horizontal: bool,
    start: f64,
    stop: f64,
    spans: Vec<(f64, f64)>,
    edges: Vec<usize>,
}

impl Channel {
    fn new(a: Rect, b: Rect, obstacles: &Obstacles) -> Self {
        let horizontal = matches!(facing(a, b), Side::Left | Side::Right);
        let (start, stop, lo, hi) = if horizontal {
            (
                a.right().min(b.right()),
                a.x.max(b.x),
                a.y.max(b.y),
                a.bottom().min(b.bottom()),
            )
        } else {
            (
                a.bottom().min(b.bottom()),
                a.y.max(b.y),
                a.x.max(b.x),
                a.right().min(b.right()),
            )
        };
        let corridor = if horizontal {
            Rect {
                x: start,
                y: lo,
                width: stop - start,
                height: hi - lo,
            }
        } else {
            Rect {
                x: lo,
                y: start,
                width: hi - lo,
                height: stop - start,
            }
        };
        let mut blocked = vec![];
        obstacles.clear_except(
            |r| corridor.overlaps(r),
            |r, _| {
                blocked.push(if horizontal {
                    (r.y, r.bottom())
                } else {
                    (r.x, r.right())
                });
                true
            },
        );
        blocked.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let mut cursor = lo;
        let mut spans = vec![];
        for (l, r) in blocked {
            if cursor < l {
                spans.push((cursor, l));
            }
            cursor = cursor.max(r);
        }
        if cursor < hi {
            spans.push((cursor, hi));
        }
        spans.sort_by(|a, b| (b.1 - b.0).total_cmp(&(a.1 - a.0)));
        Self {
            horizontal,
            start,
            stop,
            spans,
            edges: vec![],
        }
    }

    fn transverse(&self, p: Point) -> f64 {
        if self.horizontal { p.y } else { p.x }
    }

    fn points(&self, coordinate: f64, from: Rect) -> Vec<Point> {
        let point = |along| {
            if self.horizontal {
                Point {
                    x: along,
                    y: coordinate,
                }
            } else {
                Point {
                    x: coordinate,
                    y: along,
                }
            }
        };
        let forward = if self.horizontal {
            from.right() == self.start
        } else {
            from.bottom() == self.start
        };
        if forward {
            vec![point(self.start), point(self.stop)]
        } else {
            vec![point(self.stop), point(self.start)]
        }
    }

    fn span(&self) -> f64 {
        self.spans.iter().map(|(l, r)| r - l).sum()
    }
}

// A candidate straight segment stays within the union of its endpoint
// rectangles. Including the old detour keeps this index valid after each edit.
fn envelope(edge: &EdgeLayout, boxes: &[Rect]) -> Rect {
    let ends = boxes[edge.source].union(boxes[edge.target]);
    edge.points.iter().fold(ends, |area, p| {
        area.union(Rect {
            x: p.x,
            y: p.y,
            ..Rect::default()
        })
    })
}

fn ends(edge: &EdgeLayout) -> impl Iterator<Item = (NodeId, Point)> {
    edge.points
        .first()
        .map(|p| (edge.source, *p))
        .into_iter()
        .chain(edge.points.last().map(|p| (edge.target, *p)))
}

// Keep existing detours unless a common coordinate is clear. A fixed end has
// just one candidate. Parallel routes prefer the centers of equal subintervals.
pub(super) fn straighten(
    g: &Graph,
    opt: &LayoutOptions,
    boxes: &[Rect],
    edges: &mut [EdgeLayout],
    all: bool,
    direct: impl Fn(EdgeId) -> bool,
) {
    let mut groups = BTreeMap::<_, Vec<usize>>::new();
    for e in edges.iter() {
        let (a, b) = (e.source, e.target);
        if a == b || !direct(e.id) || (!all && !g.ports.contains_key(&e.id)) {
            continue;
        }
        let fixed = g.ports.get(&e.id).copied().unwrap_or_default();
        if fixed.iter().all(Option::is_some)
            || fixed[0].is_some_and(|p| p.side != facing(boxes[a], boxes[b]))
            || fixed[1].is_some_and(|p| p.side != facing(boxes[b], boxes[a]))
        {
            continue;
        }
        groups
            .entry((a.min(b), a.max(b), fixed.iter().any(Option::is_some)))
            .or_default()
            .push(e.id);
    }
    groups.retain(|_, ids| ids.iter().any(|&id| edges[id].points.len() > 2));
    if groups.is_empty() {
        return;
    }
    let obstacles = Obstacles::new(boxes.iter().copied(), std::iter::empty());
    let mut channels = vec![];
    for ((a, b, fixed), ids) in groups {
        let mut channel = Channel::new(boxes[a], boxes[b], &obstacles);
        if channel.spans.is_empty() {
            continue;
        }
        channel.edges = ids;
        channels.push((!fixed, channel));
    }
    channels.sort_by(|(a, x), (b, y)| a.cmp(b).then_with(|| x.span().total_cmp(&y.span())));
    if channels.is_empty() {
        return;
    }
    let routes = Obstacles::indexed(
        edges
            .iter()
            .map(|edge| (envelope(edge, boxes), edge.id))
            .collect(),
    );
    for (automatic, channel) in channels {
        let n = channel.edges.len() as f64;
        let across = |size: Size| {
            if channel.horizontal {
                size.height
            } else {
                size.width
            }
        };
        let label_space = channel
            .edges
            .iter()
            .filter_map(|id| g.labels.get(id))
            .map(|label| across(label.size) + opt.edge_label_gap + opt.edge_label_clearance)
            .fold(0., f64::max);
        for (slot, &id) in channel.edges.iter().enumerate() {
            let e = &edges[id];
            let mut candidates = vec![];
            if automatic {
                for &(lo, hi) in &channel.spans {
                    let midpoint = (lo + hi) / 2.;
                    let offset = slot as f64 - (n - 1.) / 2.;
                    let pitch = (hi - lo) / n;
                    let spread = pitch.max(opt.port_spacing).max(label_space);
                    if spread > pitch && (n - 1.) * spread < hi - lo {
                        candidates.push(midpoint + offset * spread);
                    }
                    candidates.push(midpoint + offset * pitch);
                    // Smaller openings can still accommodate a lane on either side.
                    candidates.extend([lo + pitch / 4., hi - pitch / 4.]);
                }
            } else {
                let ports = g.ports[&id];
                let fixed = if let Some(p) = ports[0] {
                    p.point(boxes[e.source])
                } else {
                    ports[1].unwrap().point(boxes[e.target])
                };
                let at = channel.transverse(fixed);
                if channel.spans.iter().any(|&(lo, hi)| lo <= at && at <= hi) {
                    candidates.push(at);
                }
            }
            let area = envelope(e, boxes).expanded(opt.port_spacing);
            let mut neighbors = vec![];
            routes.clear_except(
                |r| area.intersects(r),
                |_, other| {
                    if other != id {
                        neighbors.push(other);
                    }
                    true
                },
            );
            let score = |path: &EdgeLayout| {
                let mut collisions = 0;
                let mut crowded = 0;
                for &neighbor in &neighbors {
                    let other = &edges[neighbor];
                    let (crossings, shared) = conflicts(path, other);
                    collisions += crossings + shared;
                    for (i, a) in ends(path) {
                        for (j, b) in ends(other) {
                            if i == j
                                && (a.x == b.x || a.y == b.y)
                                && (a.x - b.x).abs() + (a.y - b.y).abs() < opt.port_spacing
                            {
                                crowded += 1;
                            }
                        }
                    }
                }
                (collisions, crowded, path.points.len())
            };
            let mut best = score(e);
            let mut chosen = None;
            let mut trial = e.clone();
            for at in candidates {
                trial.points = channel.points(at, boxes[e.source]);
                let cost = score(&trial);
                if cost < best {
                    best = cost;
                    chosen = Some(std::mem::take(&mut trial.points));
                    if best == (0, 0, 2) {
                        break;
                    }
                }
            }
            if let Some(points) = chosen {
                edges[id].points = points;
            }
        }
    }
}
