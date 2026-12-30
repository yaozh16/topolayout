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
            // Expanded obstacles can extend past the canvas origin.
            if j < cells && prev[j] == usize::MAX && xs[j % w] >= 0. && ys[j / w] >= 0. {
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
    let (source, target) = (boxes[e.source], boxes[e.target]);
    let a = ports[0].point(source);
    let b = ports[1].point(target);
    if a == b {
        return Err(LayoutError::Unroutable(e.id));
    }
    if opt.routing == Routing::Straight && e.source != e.target {
        e.points = vec![a, b];
        return Ok(());
    }
    // A link skipping a node in an aligned row or column must stay
    // distinguishable from a link to that node. Try the routing clearance
    // first, falling back to exact bounds when space is tight.
    let aligned = source.x + source.width / 2. == target.x + target.width / 2.
        || source.y + source.height / 2. == target.y + target.height / 2.;
    let between = |l, r, gap| {
        if aligned && !clear(l, r, boxes) {
            let mut padded: Vec<_> = boxes.iter().map(|b| b.expanded(gap)).collect();
            padded[e.source] = source;
            padded[e.target] = target;
            if let Some(path) = connect(l, r, &padded) {
                return Some(path);
            }
        }
        connect(l, r, boxes)
    };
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
            && let Some(path) = between(l, r, d)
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

// Count proper crossings and shared runs separately. A bend or endpoint
// touching another segment does not cross its open interior.
pub(super) fn conflicts(a: &EdgeLayout, b: &EdgeLayout) -> (usize, usize) {
    fn runs(e: &EdgeLayout) -> impl Iterator<Item = (bool, f64, f64, f64)> + '_ {
        e.points.windows(2).map(|p| {
            let (a, b) = (p[0], p[1]);
            if a.x == b.x {
                (true, a.x, a.y.min(b.y), a.y.max(b.y))
            } else {
                (false, a.y, a.x.min(b.x), a.x.max(b.x))
            }
        })
    }
    let (mut crossings, mut shared) = (0, 0);
    for (vertical, fixed, lo, hi) in runs(a) {
        for (other, at, start, end) in runs(b) {
            if vertical == other {
                shared += usize::from(fixed == at && lo < end && start < hi);
            } else {
                crossings += usize::from(start < fixed && fixed < end && lo < at && at < hi);
            }
        }
    }
    (crossings, shared)
}

// Try neighboring automatic contacts on one face in slot order. Reroute
// only the two affected edges and keep their other ends unchanged.
fn uncross(
    face: &mut [(usize, usize)],
    edges: &mut [EdgeLayout],
    ports: &mut [[Port; 2]],
    boxes: &[Rect],
    opt: &LayoutOptions,
) {
    for slot in 1..face.len() {
        let (i, a) = face[slot - 1];
        let (j, b) = face[slot];
        if i == j {
            continue;
        }
        let (crossings, shared) = conflicts(&edges[i], &edges[j]);
        if crossings == 0 {
            continue;
        }
        let (mut left, mut right) = (ports[i], ports[j]);
        std::mem::swap(&mut left[a], &mut right[b]);
        let (mut first, mut second) = (edges[i].clone(), edges[j].clone());
        if join(&mut first, left, boxes, opt).is_err()
            || join(&mut second, right, boxes, opt).is_err()
        {
            continue;
        }
        let (new_crossings, new_shared) = conflicts(&first, &second);
        if new_crossings >= crossings || new_shared > shared {
            continue;
        }
        // Do not move the crossing onto another edge or hide it in a shared run.
        let worse = |old: &EdgeLayout, new: &EdgeLayout, other: &EdgeLayout| {
            let (hits, shared) = conflicts(new, other);
            if hits == 0 && shared == 0 {
                return false;
            }
            let (old_hits, old_shared) = conflicts(old, other);
            hits > old_hits || shared > old_shared
        };
        if edges.iter().any(|e| {
            e.id != i && e.id != j && (worse(&edges[i], &first, e) || worse(&edges[j], &second, e))
        }) {
            continue;
        }
        edges[i] = first;
        edges[j] = second;
        ports[i] = left;
        ports[j] = right;
        face.swap(slot - 1, slot);
    }
}

pub(crate) fn reroute(
    g: &Graph,
    opt: &LayoutOptions,
    out: &mut LayoutResult,
    all: bool,
    direct: impl Fn(usize) -> bool,
) -> Result<(), LayoutError> {
    let boxes: Vec<_> = out.nodes.iter().map(|n| n.bounds).collect();
    let mut faces: Vec<[Vec<_>; 4]> = vec![Default::default(); boxes.len()];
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
                faces[a][side as usize].push((e.id, k));
                ends[k].side = side;
            }
        }
        pairs.push(ends)
    }
    for face in faces.iter().flatten() {
        for (slot, &(id, end)) in face.iter().enumerate() {
            pairs[id][end].offset = (slot + 1) as f64 / (face.len() + 1) as f64;
        }
    }
    for (e, &ports) in out.edges.iter_mut().zip(&pairs) {
        if all || g.ports.contains_key(&e.id) {
            join(e, ports, &boxes, opt)?;
        }
    }
    // A partial reroute leaves the layered solver's other contacts intact.
    if all && opt.routing == Routing::Orthogonal {
        for face in faces.iter_mut().flatten().filter(|f| f.len() > 1) {
            uncross(face, &mut out.edges, &mut pairs, &boxes, opt);
        }
    }
    if opt.routing == Routing::Orthogonal {
        super::contacts::straighten(g, opt, &boxes, &mut out.edges, all, direct);
    }
    out.width = boxes.iter().map(|r| r.right()).fold(0., f64::max);
    out.height = boxes.iter().map(|r| r.bottom()).fold(0., f64::max);
    for e in &out.edges {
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
