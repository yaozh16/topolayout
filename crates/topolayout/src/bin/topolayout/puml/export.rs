//! Export the selected JSON drawing with its original C4 presentation.
use super::{Diagram, Item};
use crate::Format;
use serde_json::{Value, json};
use topolayout::json::Drawing;
use topolayout::render::{Arrowheads, c4};

impl<'a> From<&'a Item> for c4::Item<'a> {
    fn from(item: &'a Item) -> Self {
        Self {
            id: &item.id,
            name: &item.name,
            kind: &item.kind,
            technology: &item.technology,
            description: &item.description,
            note: &item.note,
        }
    }
}

struct Spacing {
    normal: Value,
    expanded: Value,
    leader_threshold: f64,
}

impl Default for Spacing {
    fn default() -> Self {
        let options = |node, rank, edge| {
            json!({
                "bundling": "off", "port_spacing": 28.,
                "node_spacing": node, "rank_spacing": rank, "edge_spacing": edge
            })
        };
        Self {
            normal: options(106., 110., 30.),
            expanded: options(220., 150., 36.),
            leader_threshold: 16.,
        }
    }
}

fn leader_length(drawing: &Drawing<'_>) -> f64 {
    drawing
        .geometry()
        .edges
        .iter()
        .filter_map(|e| e.label.as_ref()?.leader())
        .map(|[a, b]| (a.x - b.x).hypot(a.y - b.y))
        .sum()
}

impl Diagram {
    fn content(&self) -> c4::Content<'_> {
        c4::Content {
            title: &self.title,
            legend: &self.legend,
            font: &self.style.font,
            legend_text: &self.style.legend_text,
            legend_fill: &self.style.legend_fill,
            legend_border: &self.style.legend_border,
            nodes: self.nodes.iter().map(Into::into).collect(),
            groups: self.groups.iter().map(Into::into).collect(),
            relations: self
                .relations
                .iter()
                .map(|r| c4::Caption {
                    label: &r.label,
                    technology: &r.technology,
                })
                .collect(),
        }
    }

    pub(crate) fn export(&self, format: Format) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mut art = c4::Artwork::new(self.content(), c4::Config::default())?;
        for (id, relation) in self.relations.iter().enumerate() {
            if relation.both {
                art.edge_style(id).arrows(Arrowheads::Both);
            }
        }
        let spacing = Spacing::default();
        let encode = |drawing: &Drawing<'_>| {
            format.encode(|| drawing.to_json(), || Ok(art.svg(drawing.geometry())?))
        };
        self.with_drawing(&art, spacing.normal, |drawing| {
            // Keep wider channels only if they shorten the callouts.
            let length = leader_length(drawing);
            if length > spacing.leader_threshold
                && let Ok(Some(output)) = self.with_drawing(&art, spacing.expanded, |wide| {
                    (leader_length(wide) < length).then(|| encode(wide))
                })
            {
                return output;
            }
            encode(drawing)
        })?
    }
}
