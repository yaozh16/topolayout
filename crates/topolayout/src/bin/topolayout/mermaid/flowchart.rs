//! Build a JSON v1 graph in declaration order and keep flowchart styling by visible ID.
mod syntax;

use crate::Format;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use syntax::Line;
use topolayout::json::PreparedRequest;
use topolayout::render::{NodeShape, Styles, Svg, TextConfig, TextLayout};

struct Node<'a> {
    id: &'a str,
    text: String,
    shape: NodeShape,
    parent: Option<&'a str>,
}

#[derive(Default)]
struct Chart<'a> {
    indices: HashMap<&'a str, usize>,
    nodes: Vec<Node<'a>>,
    groups: Vec<Value>,
    group_ids: HashSet<&'a str>,
    stack: Vec<&'a str>,
    edges: Vec<Value>,
    styles: Styles,
}

pub(super) fn export<'a>(
    header: usize,
    direction: &str,
    lines: impl Iterator<Item = (usize, &'a str)>,
    format: Format,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let direction = match direction {
        "" | "TD" => "TB",
        "TB" | "BT" | "LR" | "RL" => direction,
        _ => return Err(format!("Mermaid line {header}: unknown direction {direction}").into()),
    };
    let mut chart = Chart::default();
    let mut last = header;
    for (number, statement) in lines {
        last = number;
        chart
            .statement(statement)
            .map_err(|message| format!("Mermaid line {number}: {message}"))?;
    }
    if let Some(id) = chart.stack.last() {
        return Err(format!("Mermaid line {last}: unclosed subgraph {id}").into());
    }
    chart.export(direction, format)
}

impl<'a> Chart<'a> {
    fn statement(&mut self, statement: &'a str) -> Result<(), String> {
        if statement == "end" {
            self.stack.pop().ok_or("unexpected end")?;
            return Ok(());
        }
        if let Some(rest) = statement
            .strip_prefix("subgraph")
            .and_then(|s| s.strip_prefix(char::is_whitespace))
        {
            let (id, text) = Line::group(rest.trim())?;
            self.groups
                .push(json!({"id": id, "text": text, "parent": self.stack.last()}));
            self.group_ids.insert(id);
            self.stack.push(id);
            return Ok(());
        }

        // Each pair of adjacent endpoint lists contributes its own set of links.
        let mut line = Line(statement);
        let mut sources = self.endpoints(&mut line)?;
        while !line.0.is_empty() {
            let link = line.link()?;
            let targets = self.endpoints(&mut line)?;
            for source in &sources {
                for target in &targets {
                    let mut edge = json!({"source": source, "target": target});
                    if let Some(text) = &link.text {
                        edge["label"] = json!({"text": text});
                    }
                    link.apply(self.styles.edge(self.edges.len()));
                    self.edges.push(edge);
                }
            }
            sources = targets;
        }
        Ok(())
    }

    fn endpoints(&mut self, line: &mut Line<'a>) -> Result<Vec<&'a str>, String> {
        let mut ids = Vec::new();
        loop {
            let id = line.id()?;
            ids.push(id);
            let index = *self.indices.entry(id).or_insert_with(|| {
                self.nodes.push(Node {
                    id,
                    text: id.into(),
                    shape: NodeShape::Rectangle,
                    parent: None,
                });
                self.nodes.len() - 1
            });
            let node = &mut self.nodes[index];
            // A link may refer to a node before its label or subgraph is declared.
            if node.parent.is_none() || node.parent.is_some_and(|p| self.stack.contains(&p)) {
                node.parent = self.stack.last().copied().or(node.parent);
            }
            if let Some((shape, text)) = line.shape()? {
                node.shape = shape;
                node.text = text;
            }
            if !line.take("&") {
                return Ok(ids);
            }
        }
    }

    fn export(
        mut self,
        direction: &str,
        format: Format,
    ) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let mut nodes = Vec::new();
        for node in self.nodes {
            // The engine can route to a subgraph's frame directly, even for forward references.
            if self.group_ids.contains(node.id) {
                continue;
            }
            let text = TextLayout::measure(&node.text, &TextConfig::node())?;
            let size = node.shape.enclosing_size(text.size);
            self.styles
                .node(nodes.len())
                .shape(node.shape)
                .text_layout(text);
            nodes.push(json!({
                "id": node.id, "text": node.text, "parent": node.parent,
                "width": size.width, "height": size.height
            }));
        }
        let request = PreparedRequest::from_value(&json!({
            "options": {"direction": direction, "bundling": "off"},
            "nodes": nodes, "groups": self.groups, "edges": self.edges
        }))?;
        let drawing = request.layout()?;
        format.encode(
            || drawing.to_json(),
            || {
                let svg = Svg::new(
                    drawing.geometry(),
                    &self.styles,
                    |i| drawing.node_text(i),
                    |i| drawing.group_text(i),
                );
                Ok(svg.to_string().into_bytes())
            },
        )
    }
}
