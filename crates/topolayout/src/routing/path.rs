//! Rectilinear paths between two contacts in an already placed scope.
use crate::{Point, Rect};
use std::collections::VecDeque;

fn clear(a: Point, b: Point, boxes: &[Rect]) -> bool {
    boxes.iter().all(|r| !r.crosses(a, b))
}

/// Try elbows first. The fallback walks lines through obstacle sides. The
/// midpoint of every obstacle is included to prevent jumping over thin boxes.
pub(crate) fn connect(a: Point, b: Point, boxes: &[Rect]) -> Option<Vec<Point>> {
    for bend in [Point { x: a.x, y: b.y }, Point { x: b.x, y: a.y }] {
        if clear(a, bend, boxes) && clear(bend, b, boxes) {
            return Some(vec![a, bend, b]);
        }
    }
    let mut xs = vec![a.x, b.x];
    let mut ys = vec![a.y, b.y];
    for &r in boxes {
        xs.extend([r.x, r.x + r.width / 2., r.right()]);
        ys.extend([r.y, r.y + r.height / 2., r.bottom()]);
    }
    for axis in [&mut xs, &mut ys] {
        axis.sort_by(f64::total_cmp);
        axis.dedup();
    }
    let w = xs.len();
    let cells = w.checked_mul(ys.len())?;
    if cells > 2_000_000 {
        return None;
    }
    let pos = |axis: &[f64], x: f64| axis.partition_point(|&v| v < x);
    let index = |p: Point| pos(&ys, p.y) * w + pos(&xs, p.x);
    let point = |i: usize| Point {
        x: xs[i % w],
        y: ys[i / w],
    };
    let (mut prev, mut q) = (vec![usize::MAX; cells], VecDeque::new());
    for &r in boxes {
        let l = pos(&xs, r.x) + 1;
        let h = pos(&xs, r.right());
        for y in pos(&ys, r.y) + 1..pos(&ys, r.bottom()) {
            if l < h {
                prev[y * w + l..y * w + h].fill(cells)
            }
        }
    }
    let start = index(a);
    let goal = index(b);
    prev[start] = start;
    q.push_back(start);
    while let Some(i) = q.pop_front() {
        if i == goal {
            let mut p = i;
            let mut route = vec![b];
            while p != start {
                p = prev[p];
                route.push(point(p))
            }
            route.reverse();
            return route
                .windows(2)
                .all(|s| clear(s[0], s[1], boxes))
                .then_some(route);
        }
        for j in [
            i.wrapping_sub(w),
            i + w,
            if i % w > 0 { i - 1 } else { i },
            if i % w + 1 < w { i + 1 } else { i },
        ] {
            if j < cells && prev[j] == usize::MAX {
                prev[j] = i;
                q.push_back(j)
            }
        }
    }
    None
}

use crate::{EdgeLayout, Graph, LayoutError, LayoutOptions, LayoutResult, Port, Routing, Side};

pub(crate) fn facing(a: Rect, b: Rect) -> Side {
    if a.right() <= b.x {
        Side::Right
    } else if b.right() <= a.x {
        Side::Left
    } else if a.bottom() <= b.y {
        Side::Bottom
    } else {
        Side::Top
    }
}
pub(crate) fn lead(p: Point, side: Side, d: f64) -> Point {
    match side {
        Side::Right => Point { x: p.x + d, ..p },
        Side::Left => Point { x: p.x - d, ..p },
        Side::Top => Point { y: p.y - d, ..p },
        Side::Bottom => Point { y: p.y + d, ..p },
    }
}
fn join(
    e: &mut EdgeLayout,
    ports: [Port; 2],
    boxes: &[Rect],
    opt: &LayoutOptions,
) -> Result<(), LayoutError> {
    let a = ports[0].point(boxes[e.source]);
    let b = ports[1].point(boxes[e.target]);
    if a == b {
        return Err(LayoutError::Unroutable(e.id));
    }
    if opt.routing == Routing::Straight && e.source != e.target {
        e.points = vec![a, b];
        return Ok(());
    }
    let mut d = opt
        .edge_spacing
        .min(opt.node_spacing / 3.)
        .min(opt.rank_spacing / 3.);
    for _ in 0..12 {
        // Stagger turns from different contacts along the same face.
        let distance = |port: Port| {
            if opt.bundling == crate::Bundling::Off {
                d * (1.5 - port.offset)
            } else {
                d
            }
        };
        let l = lead(a, ports[0].side, distance(ports[0]));
        let r = lead(b, ports[1].side, distance(ports[1]));
        if l.x >= 0.
            && l.y >= 0.
            && r.x >= 0.
            && r.y >= 0.
            && clear(a, l, boxes)
            && clear(b, r, boxes)
            && let Some(path) = connect(l, r, boxes)
        {
            e.points = vec![a];
            e.points.extend(path);
            e.points.push(b);
            super::simplify(&mut e.points);
            return Ok(());
        }
        d /= 2.;
    }
    e.points = connect(a, b, boxes).ok_or(LayoutError::Unroutable(e.id))?;
    super::simplify(&mut e.points);
    Ok(())
}

pub(crate) fn reroute(
    g: &Graph,
    opt: &LayoutOptions,
    out: &mut LayoutResult,
    all: bool,
) -> Result<(), LayoutError> {
    let boxes: Vec<_> = out.nodes.iter().map(|n| n.bounds).collect();
    let mut counts = vec![[0usize; 4]; boxes.len()];
    let mut pairs = Vec::with_capacity(out.edges.len());
    for e in &out.edges {
        let specified = g.ports.get(&e.id).copied().unwrap_or_default();
        let mut ends = [Port {
            side: Side::Right,
            offset: 0.,
        }; 2];
        for (k, (a, b)) in [(e.source, e.target), (e.target, e.source)]
            .into_iter()
            .enumerate()
        {
            let side = if a == b {
                Side::Right
            } else {
                facing(boxes[a], boxes[b])
            };
            if let Some(port) = specified[k] {
                ends[k] = port
            } else {
                let cnt = &mut counts[a][side as usize];
                *cnt += 1;
                ends[k] = Port {
                    side,
                    offset: *cnt as f64,
                }
            }
        }
        pairs.push(ends)
    }
    out.width = boxes.iter().map(|r| r.right()).fold(0., f64::max);
    out.height = boxes.iter().map(|r| r.bottom()).fold(0., f64::max);
    for (e, mut ports) in out.edges.iter_mut().zip(pairs) {
        if all || g.ports.contains_key(&e.id) {
            for (k, a) in [e.source, e.target].into_iter().enumerate() {
                if g.ports.get(&e.id).is_none_or(|p| p[k].is_none()) {
                    ports[k].offset /= (counts[a][ports[k].side as usize] + 1) as f64;
                }
            }
            join(e, ports, &boxes, opt)?;
        }
        for p in &e.points {
            if !p.x.is_finite() || !p.y.is_finite() {
                return Err(LayoutError::NumericOverflow);
            }
            out.width = out.width.max(p.x);
            out.height = out.height.max(p.y)
        }
    }
    Ok(())
}
