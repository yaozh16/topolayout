//! Translate nested C4 items and directional hints to JSON v1 geometry requests.
use super::{Diagram, Item};
use serde_json::{Value, json};
use topolayout::{EdgeLabel, LayoutResult, Size};
use topolayout_json::PreparedRequest;

impl Diagram {
    // Lift cross-boundary hints to the sibling pair at their common ancestor.
    fn path<'a>(&'a self, id: &str, line: usize) -> Result<Vec<&'a Item>, String> {
        let mut item = self
            .nodes
            .iter()
            .chain(&self.groups)
            .find(|n| n.id == id)
            .ok_or_else(|| format!("PUML line {line}: unknown alias {id}"))?;
        let mut ids = vec![item];
        while let Some(parent) = item.parent {
            item = &self.groups[parent];
            ids.push(item);
        }
        ids.reverse();
        Ok(ids)
    }

    pub fn request(
        &self,
        sizes: &[Size],
        captions: &[EdgeLabel],
        expanded: bool,
    ) -> Result<PreparedRequest, String> {
        let parent = |item: &Item| item.parent.map(|i| &self.groups[i].id);
        let groups: Vec<_> = self
            .groups
            .iter()
            .map(|g| json!({"id":g.id,"parent":parent(g)}))
            .collect();
        let nodes: Vec<_> = self
            .nodes
            .iter()
            .zip(sizes)
            .map(|(n, s)| json!({"id":n.id,"parent":parent(n),"width":s.width,"height":s.height}))
            .collect();
        let edges: Vec<_> = self
            .relations
            .iter()
            .zip(captions)
            .map(|(r, caption)| {
                let mut edge = json!({"source":r.source,"target":r.target});
                if !caption.text.is_empty() {
                    edge["label"] = json!({
                        "text":caption.text,
                        "width":caption.size.width,
                        "height":caption.size.height,
                    });
                }
                edge
            })
            .collect();
        let mut rules = vec![vec![]; self.groups.len() + 1];
        let mut aligned = vec![false; self.groups.len() + 1];
        for order in &self.orders {
            let a = self.path(&order.source, order.line)?;
            let b = self.path(&order.target, order.line)?;
            if let Some((a, b)) = a.into_iter().zip(b).find(|(a, b)| a.id != b.id) {
                let scope = a.parent.unwrap_or(self.groups.len());
                let (a, b) = (&a.id, &b.id);
                let axis = if order.horizontal { "x" } else { "y" };
                rules[scope].push(json!({"type":"order","axis":axis,"items":[a,b]}));
                if order.horizontal {
                    aligned[scope] = true;
                    rules[scope].push(json!({"type":"align","axis":"y","items":[a,b]}));
                }
            }
        }
        let (node, rank, edge) = if expanded {
            (220, 150, 36)
        } else {
            (106, 110, 30)
        };
        let mut request = json!({"groups":groups,"nodes":nodes,"edges":edges,
            "options":{"bundling":"off","node_spacing":node,"rank_spacing":rank,"edge_spacing":edge,"port_spacing":28}});
        let mut prepare = |rules: &[Vec<Value>]| {
            request["constraints"] = Value::Array(rules.iter().flatten().cloned().collect());
            PreparedRequest::parse(&serde_json::to_vec(&request).map_err(|e| e.to_string())?)
        };
        let first = prepare(&rules)?;
        if aligned.contains(&true) {
            let drawing = first.layout().map_err(|e| e.to_string())?;
            if self.compact(drawing.geometry(), &aligned, rank as f64, &mut rules) {
                return prepare(&rules);
            }
        }
        Ok(first)
    }

    // Horizontal hints can move an entire rank onto another one. Close
    // empty bands left behind, keeping the sibling order and alignment.
    fn compact(
        &self,
        layout: &LayoutResult,
        aligned: &[bool],
        gap: f64,
        rules: &mut [Vec<Value>],
    ) -> bool {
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
                    pins.push(json!({"type":"pin","id":id,"x":b.x-left,"y":b.y-top-removed}));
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
