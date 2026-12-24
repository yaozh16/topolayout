//! Fold long strips of disconnected components into shelves in insertion order.
use crate::{graph::Component, *};

pub(super) fn compact(out: &mut LayoutResult, parts: &[Component], opt: &LayoutOptions) {
    if parts.len() < 4 {
        return;
    }
    let horizontal = matches!(
        opt.direction,
        Direction::LeftToRight | Direction::RightToLeft
    );
    let (w, h) = if horizontal {
        (out.height, out.width)
    } else {
        (out.width, out.height)
    };
    if w <= h * 2.5 {
        return;
    }
    let gap = opt.node_spacing;
    let mut boxes = Vec::new();
    for part in parts {
        let (mut left, mut right, mut bottom) = (f64::INFINITY, 0f64, 0f64);
        let mut visit = |p: Point| {
            let (x, y) = if horizontal { (p.y, p.x) } else { (p.x, p.y) };
            left = left.min(x);
            right = right.max(x);
            bottom = bottom.max(y)
        };
        for &id in &part.nodes {
            let r = out.nodes[id].bounds;
            visit(Point { x: r.x, y: r.y });
            visit(Point {
                x: r.right(),
                y: r.bottom(),
            });
        }
        for &id in &part.edges {
            for &p in &out.edges[id].points {
                visit(p)
            }
        }
        boxes.push((left, right - left, bottom));
    }
    let target = boxes
        .iter()
        .map(|&(_, w, h)| (w + gap) * (h + gap))
        .sum::<f64>()
        .sqrt()
        * 1.25;
    let (mut x, mut y, mut width, mut height) = (0., 0., 0f64, 0f64);
    let mut shifts = vec![];
    for (left, span, depth) in boxes {
        if x > 0. && x + span > target {
            x = 0.;
            y = height + gap
        }
        shifts.push(if horizontal {
            (y, x - left)
        } else {
            (x - left, y)
        });
        width = width.max(x + span);
        height = height.max(y + depth);
        x += span + gap;
    }
    if width.max(height) >= w || width * height > w * h * 3. {
        return;
    }
    for (part, (dx, dy)) in parts.iter().zip(shifts) {
        for &id in &part.nodes {
            let b = &mut out.nodes[id].bounds;
            b.x += dx;
            b.y += dy
        }
        for &id in &part.edges {
            for p in &mut out.edges[id].points {
                p.x += dx;
                p.y += dy
            }
        }
    }
    (out.width, out.height) = if horizontal {
        (height, width)
    } else {
        (width, height)
    };
}
