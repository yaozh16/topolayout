//! Cache component-local geometry by complete geometry inputs, never by name alone.
use crate::{graph, *};
use std::collections::BTreeMap;

struct Entry {
    sizes: Vec<Size>,
    edges: Vec<(NodeId, NodeId)>,
    labels: BTreeMap<EdgeId, EdgeLabel>,
    drawing: LayoutResult,
}
#[derive(Default)]
pub(crate) struct Cache {
    entries: BTreeMap<NodeId, Entry>,
    options: Option<LayoutOptions>,
    pub(crate) hits: usize,
}

impl Cache {
    pub(crate) fn run(
        &mut self,
        g: &Graph,
        opt: &LayoutOptions,
    ) -> Result<LayoutResult, LayoutError> {
        self.hits = 0;
        if self.options != Some(*opt) {
            self.entries.clear()
        }
        self.options = Some(*opt);
        let mut next = BTreeMap::new();
        let mut map = vec![0; g.sizes.len()];
        let mut out = super::empty(g, opt);
        let sideways = matches!(
            opt.direction,
            Direction::LeftToRight | Direction::RightToLeft
        );
        let parts = graph::split(g);
        for c in &parts {
            let key = c.nodes[0];
            for (i, &v) in c.nodes.iter().enumerate() {
                map[v] = i
            }
            let local_edge = |&id: &usize| {
                let (a, b) = g.edges[id];
                (map[a], map[b])
            };
            let mut labels = BTreeMap::new();
            if !g.labels.is_empty() {
                for (i, id) in c.edges.iter().enumerate() {
                    if let Some(label) = g.labels.get(id) {
                        labels.insert(i, label.clone());
                    }
                }
            }
            let entry = if let Some(saved) = self.entries.remove(&key).filter(|e| {
                e.sizes
                    .iter()
                    .copied()
                    .eq(c.nodes.iter().map(|&v| g.sizes[v]))
                    && e.edges.iter().copied().eq(c.edges.iter().map(local_edge))
                    && e.labels == labels
            }) {
                self.hits += 1;
                saved
            } else {
                let local = Graph {
                    labels,
                    sizes: c.nodes.iter().map(|&v| g.sizes[v]).collect(),
                    edges: c.edges.iter().map(local_edge).collect(),
                    ..Default::default()
                };
                let drawing = super::solve(&local, opt, None).map_err(|err| match err {
                    LayoutError::Unroutable(i) => LayoutError::Unroutable(c.edges[i]),
                    e => e,
                })?;
                Entry {
                    sizes: local.sizes,
                    edges: local.edges,
                    labels: local.labels,
                    drawing,
                }
            };
            let r = &entry.drawing;
            let offset = if next.is_empty() {
                0.
            } else if sideways {
                out.height + opt.node_spacing
            } else {
                out.width + opt.node_spacing
            };
            let (dx, dy) = if sideways { (0., offset) } else { (offset, 0.) };
            for (v, &id) in r.nodes.iter().zip(&c.nodes) {
                out.nodes[id].bounds = Rect {
                    x: v.bounds.x + dx,
                    y: v.bounds.y + dy,
                    ..v.bounds
                }
            }
            for (e, &id) in r.edges.iter().zip(&c.edges) {
                out.edges[id].points = e
                    .points
                    .iter()
                    .map(|p| Point {
                        x: p.x + dx,
                        y: p.y + dy,
                    })
                    .collect()
            }
            out.width = out.width.max(dx + r.width);
            out.height = out.height.max(dy + r.height);
            next.insert(key, entry);
        }
        super::packing::compact(&mut out, &parts, opt);
        self.entries = next;
        if !out.width.is_finite() || !out.height.is_finite() {
            return Err(LayoutError::NumericOverflow);
        }
        Ok(out)
    }
}
