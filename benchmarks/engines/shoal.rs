//! Map example IDs to Shoal indices and return rectangles and paths in input order.
use super::{Duration, NonZeroUsize, Result, measure};
use merman_layout_shoal as s;
use serde_json::{Value, json};
use std::collections::HashMap;

fn rectangle(id: &Value, r: &s::Rect) -> Value {
    json!({"id":id, "x":r.x, "y":r.y, "width":r.width, "height":r.height})
}

pub fn run(input: &[u8], repeat: NonZeroUsize) -> Result<(String, Duration)> {
    let doc: Value = serde_json::from_slice(input)?;
    let nodes = doc["nodes"].as_array().unwrap();
    let edges = doc["edges"].as_array().map_or(&[][..], Vec::as_slice);
    let groups = doc["groups"].as_array().map_or(&[][..], Vec::as_slice);
    let options = &doc["options"];
    let mut graph = s::Graph::default();
    graph.direction = match options["direction"].as_str() {
        Some("LR") => s::Direction::Right,
        Some("RL") => s::Direction::Left,
        Some("BT") => s::Direction::Up,
        _ => s::Direction::Down,
    };

    // Resolve parent and terminal references before the timed loop.
    let ids = |items: &[Value]| {
        items
            .iter()
            .enumerate()
            .map(|(i, n)| (n["id"].as_str().unwrap().to_owned(), i as u32))
            .collect::<HashMap<_, _>>()
    };
    let group_ids = ids(groups);
    let node_ids = ids(nodes);
    let parent = |n: &Value| n["parent"].as_str().map(|name| s::GroupId(group_ids[name]));
    for (i, group) in groups.iter().enumerate() {
        let mut spec = s::GroupSpec::new(i as u32);
        spec.parent = parent(group);
        graph.groups.push(spec);
    }
    let defaults = &doc["node_defaults"];
    let size = ::topolayout::Graph::DEFAULT_NODE_SIZE;
    let width = defaults["width"].as_f64().unwrap_or(size.width);
    let height = defaults["height"].as_f64().unwrap_or(size.height);
    for (i, node) in nodes.iter().enumerate() {
        let size = s::Size {
            width: node["width"].as_f64().unwrap_or(width),
            height: node["height"].as_f64().unwrap_or(height),
        };
        let mut spec = s::NodeSpec::new(size, i as u32);
        spec.parent = parent(node);
        graph.nodes.push(spec);
    }
    let endpoint = |id: &Value| s::NodeId(node_ids[id.as_str().unwrap()]).into();
    for edge in edges {
        graph.edges.push(s::EdgeSpec::new(
            endpoint(&edge["source"]),
            endpoint(&edge["target"]),
        ));
    }
    let mut opt = s::Options::default();
    opt.routing = s::RoutingStyle::Orthogonal;
    opt.bus_routing = options["bundling"] != "off";
    opt.spacing.node = options["node_spacing"].as_f64().unwrap_or(60.);
    opt.spacing.rank = options["rank_spacing"].as_f64().unwrap_or(72.);
    opt.spacing.edge = options["edge_spacing"].as_f64().unwrap_or(16.);
    opt.spacing.port_sep = options["port_spacing"].as_f64().unwrap_or(16.);
    let (result, elapsed) =
        measure(repeat, || s::layout(&graph, &opt)).map_err(|e| format!("{e:?}"))?;

    // Convert only the final layout to the shared drawing format.
    let g = result.geometry;
    let nodes: Vec<_> = nodes
        .iter()
        .zip(&g.nodes)
        .map(|(n, r)| rectangle(&n["id"], r))
        .collect();
    let groups: Vec<_> = groups
        .iter()
        .zip(&g.groups)
        .map(|(n, r)| rectangle(&n["id"], &r.rect))
        .collect();
    let edges: Vec<_> = edges
        .iter()
        .zip(&g.edges)
        .enumerate()
        .map(|(id, (edge, route))| {
            let points: Vec<_> = route.points.iter().map(|p| [p.x, p.y]).collect();
            json!({"id":id, "source":edge["source"], "target":edge["target"], "points":points})
        })
        .collect();
    let doc = json!({"width":g.bounds.width,"height":g.bounds.height,"nodes":nodes,"groups":groups,"edges":edges});
    Ok((doc.to_string(), elapsed))
}
