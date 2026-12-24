//! Merge nearby member rectangles only when the combined fill is unambiguous.
use crate::*;

pub(super) fn paint(regions: &mut [RegionLayout], drawing: &mut LayoutResult, opt: &LayoutOptions) {
    let gap = opt
        .edge_spacing
        .min(opt.node_spacing / 2.)
        .min(opt.rank_spacing / 2.)
        * 0.5;
    let mut inside = vec![false; drawing.nodes.len()];
    for region in regions.iter_mut().filter(|r| r.anchor.is_none()) {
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
