//! Convert C4 cards, containment and directional hints to JSON v1 requests.
use super::{Diagram, Item};
use serde_json::{Value, json};
use topolayout::json::{Drawing, PreparedRequest};
use topolayout::render::c4::Artwork;

impl Diagram {
    // Preserve alias order so the renderer can match cards to the returned geometry.
    fn request(&self, art: &Artwork<'_>, options: Value) -> Value {
        let parent = |item: &Item| item.parent.map(|i| &self.groups[i].id);
        let groups = self
            .groups
            .iter()
            .map(|g| json!({"id": g.id, "parent": parent(g)}));
        let nodes = self.nodes.iter().zip(art.sizes()).map(|(n, size)| {
            json!({"id": n.id, "parent": parent(n), "width": size.width, "height": size.height})
        });
        let edges = self.relations.iter().zip(art.captions()).map(|(rel, caption)| {
            let mut edge = json!({"source": rel.source, "target": rel.target});
            if !caption.text.is_empty() {
                edge["label"] = json!({
                    "text": caption.text, "width": caption.size.width, "height": caption.size.height
                });
            }
            edge
        });
        let mut input = json!({});
        input["groups"] = groups.collect();
        input["nodes"] = nodes.collect();
        input["edges"] = edges.collect();
        input["options"] = options;
        input
    }

    // Lift cross-boundary hints to the sibling pair at their common ancestor.
    fn path<'a>(&'a self, id: &str, line: usize) -> Result<Vec<&'a Item>, String> {
        let mut item = self
            .nodes
            .iter()
            .chain(&self.groups)
            .find(|n| n.id == id)
            .ok_or_else(|| format!("{} line {line}: unknown alias {id}", self.source()))?;
        let mut ids = vec![item];
        while let Some(parent) = item.parent {
            item = &self.groups[parent];
            ids.push(item);
        }
        ids.reverse();
        Ok(ids)
    }

    pub(super) fn with_drawing<T>(
        &self,
        art: &Artwork<'_>,
        options: Value,
        use_drawing: impl FnOnce(&Drawing<'_>) -> T,
    ) -> Result<T, Box<dyn std::error::Error>> {
        let mut input = self.request(art, options);
        let mut rules = vec![vec![]; self.groups.len() + 1];
        let mut aligned = vec![false; self.groups.len() + 1];
        for order in &self.orders {
            let a = self.path(&order.source, order.line)?;
            let b = self.path(&order.target, order.line)?;
            if let Some((a, b)) = a.into_iter().zip(b).find(|(a, b)| a.id != b.id) {
                let scope = a.parent.unwrap_or(self.groups.len());
                let axis = if order.horizontal { "x" } else { "y" };
                let items = [&a.id, &b.id];
                rules[scope].push(json!({"type": "order", "axis": axis, "items": items}));
                if order.horizontal {
                    rules[scope].push(json!({"type": "align", "axis": "y", "items": items}));
                    aligned[scope] = true;
                }
            }
        }

        // A second pass replaces only the constraints of compacted scopes.
        let mut prepare = |rules: &[Vec<Value>]| {
            input["constraints"] = rules.iter().flatten().cloned().collect();
            PreparedRequest::from_value(&input)
        };
        let mut request = prepare(&rules)?;
        let mut drawing = request.layout()?;
        if aligned.contains(&true)
            && self.compact(
                &drawing,
                &aligned,
                request.options().rank_spacing,
                &mut rules,
            )
        {
            request = prepare(&rules)?;
            drawing = request.layout()?;
        }
        Ok(use_drawing(&drawing))
    }

    // Horizontal hints can move an entire rank onto another one. Close
    // empty bands left behind, keeping the sibling order and alignment.
    fn compact(
        &self,
        drawing: &Drawing<'_>,
        aligned: &[bool],
        gap: f64,
        rules: &mut [Vec<Value>],
    ) -> bool {
        let layout = drawing.geometry();
        let root = self.groups.len();
        let mut scopes = vec![vec![]; root + 1];
        for (n, placed) in self.nodes.iter().zip(&layout.nodes) {
            scopes[n.parent.unwrap_or(root)].push((&n.id, placed.bounds));
        }
        let mut changed = false;
        // Process inner scopes first. A shorter child frame can free up
        // additional space above and below its row in the parent.
        for i in (0..root).rev().chain([root]) {
            let row = &mut scopes[i];
            let mut removed = 0.;
            if aligned[i] && !row.is_empty() {
                row.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
                let left = row.iter().map(|(_, b)| b.x).fold(f64::INFINITY, f64::min);
                let top = row[0].1.y;
                let mut end = top;
                let mut pins = vec![];
                for (id, b) in row {
                    removed += (b.y - end - gap).max(0.);
                    end = end.max(b.bottom());
                    pins.push(json!({
                        "type": "pin", "id": id, "x": b.x - left, "y": b.y - top - removed
                    }));
                }
                if removed < 1. {
                    removed = 0.;
                } else {
                    // The pins capture the original alignment. Applying both
                    // can turn rounding differences into constraint conflicts.
                    rules[i] = pins;
                    changed = true;
                }
            }
            if i != root {
                let g = &self.groups[i];
                let mut b = layout.groups[i].bounds;
                b.y += removed / 2.;
                b.height -= removed;
                scopes[g.parent.unwrap_or(root)].push((&g.id, b));
            }
        }
        changed
    }
}
