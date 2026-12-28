//! Merge nearby member rectangles only when the combined fill is unambiguous.
use crate::*;

pub(super) fn connect(
    graph: &mut Graph,
    regions: &mut [RegionLayout],
    spec: &ViewSpec,
    origins: &OriginMap,
    opt: &LayoutOptions,
) -> Result<LayoutResult, LayoutError> {
    // A crowded set has a marker instead of a frame. Route to it directly.
    let mut contacts = Vec::new();
    for (&original, ends) in &spec.contacts {
        let Some(&EdgeTarget::Visible(id)) = origins.edge_map.get(original) else {
            continue;
        };
        for (target, set) in [false, true].into_iter().zip(ends) {
            let Some(set) = *set else { continue };
            if let Some(marker) = regions[set].anchor {
                let pair = &mut graph.edges[id];
                if target {
                    pair.1 = marker
                } else {
                    pair.0 = marker
                }
            } else {
                contacts.push((id, target, set));
            }
        }
    }
    let mut drawing = graph.place(opt, None)?;
    paint(regions, &drawing, opt);
    let base = drawing.nodes.len() + drawing.groups.len();
    for (id, target, set) in contacts {
        let edge = &mut drawing.edges[id];
        if target {
            edge.points.reverse();
        }
        let path = &mut edge.points;
        let area = regions[set]
            .areas
            .iter()
            .find(|r| r.contains(path[0]))
            .ok_or(LayoutError::Unroutable(id))?;
        if graph.ports.contains_key(&id) || !direct(path, *area, &drawing.nodes, &drawing.groups) {
            clip(path, *area).ok_or(LayoutError::Unroutable(id))?;
        }
        if target {
            edge.points.reverse();
            edge.target = base + set;
        } else {
            edge.source = base + set;
        }
    }
    let drawing = drawing.with_jumps(opt).with_labels(graph, false)?;
    if !graph.labels.is_empty() {
        // Labels can shift the whole drawing.
        paint(regions, &drawing, opt);
    }
    Ok(drawing)
}

// Extend the opposite contact straight to a clear face of the region.
fn direct(path: &mut Vec<Point>, area: Rect, nodes: &[NodeLayout], groups: &[GroupLayout]) -> bool {
    let &[.., prev, end] = path.as_slice() else {
        return false;
    };
    let p = Point {
        x: end.x.clamp(area.x, area.right()),
        y: end.y.clamp(area.y, area.bottom()),
    };
    let aligned = (p.x == end.x && prev.x == end.x && (p.y - end.y) * (prev.y - end.y) > 0.)
        || (p.y == end.y && prev.y == end.y && (p.x - end.x) * (prev.x - end.x) > 0.);
    if !aligned
        || nodes.iter().any(|n| n.bounds.crosses(p, end))
        || groups
            .iter()
            .any(|g| !g.bounds.contains(p) && !g.bounds.contains(end) && g.bounds.crosses(p, end))
    {
        return false;
    }
    path.clear();
    path.extend([p, end]);
    true
}

// Replace the run inside a member's frame by its exact exit point.
fn clip(path: &mut Vec<Point>, area: Rect) -> Option<()> {
    let i = path.iter().position(|&p| !area.contains(p))?;
    let (a, b) = (path[i - 1], path[i]);
    let mut t = 1.0_f64;
    for (start, end, low, high) in [
        (a.x, b.x, area.x, area.right()),
        (a.y, b.y, area.y, area.bottom()),
    ] {
        if end < low || end > high {
            t = t.min((end.clamp(low, high) - start) / (end - start));
        }
    }
    path.drain(..i - 1);
    path[0] = Point {
        x: a.x + t * (b.x - a.x),
        y: a.y + t * (b.y - a.y),
    };
    Some(())
}

pub(super) fn paint(regions: &mut [RegionLayout], drawing: &LayoutResult, opt: &LayoutOptions) {
    let gap = opt
        .edge_spacing
        .min(opt.node_spacing / 2.)
        .min(opt.rank_spacing / 2.)
        * 0.5;
    let mut inside = vec![false; drawing.nodes.len()];
    for region in regions.iter_mut().filter(|r| r.anchor.is_none()) {
        region.areas.clear();
        for &id in &region.members {
            inside[id] = true
        }
        let clear = |b: Rect| {
            drawing
                .nodes
                .iter()
                .all(|n| inside[n.id] || !b.overlaps(n.bounds))
        };
        let mut boxes: Vec<_> = region
            .members
            .iter()
            .map(|&i| drawing.nodes[i].bounds)
            .collect();
        boxes.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
        for b in boxes {
            let x = (b.x - gap).max(0.);
            let y = (b.y - gap).max(0.);
            let outer = Rect {
                x,
                y,
                width: (b.right() + gap).min(drawing.width) - x,
                height: (b.bottom() + gap).min(drawing.height) - y,
            };
            let fill = if clear(outer) { outer } else { b };
            if let Some(last) = region.areas.last_mut() {
                let area = last.union(fill);
                if area.width <= last.width + fill.width + opt.node_spacing
                    && area.height <= last.height + fill.height + opt.rank_spacing
                    && clear(area)
                {
                    *last = area;
                    continue;
                }
            }
            region.areas.push(fill);
        }
        for &id in &region.members {
            inside[id] = false
        }
    }
}
