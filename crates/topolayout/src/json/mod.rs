//! Shared, versioned JSON boundary. Keep serialization outside the geometry SDK.
mod style;
mod text;
use crate::core::*;
use serde::Deserialize;
use std::collections::HashMap;
pub use style::StyleSelector;
use text::{Length, Metrics};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    #[serde(default)]
    style: style::Content,
    font_size: Option<f64>,
    #[serde(default)]
    member_defaults: TextDefaults,
    #[serde(default)]
    proxy_defaults: TextDefaults,
    #[serde(default)]
    edge_label_defaults: TextDefaults,
    #[serde(default)]
    version: Option<u32>,
    view: Option<View>,
    #[serde(default)]
    node_defaults: NodeDefaults,
    #[serde(default)]
    group_defaults: TextDefaults,
    nodes: Vec<Node>,
    #[serde(default)]
    edges: Vec<Edge>,
    #[serde(default)]
    groups: Vec<Group>,
    #[serde(default)]
    constraints: Vec<Rule>,
    #[serde(default)]
    options: Options,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct View {
    #[serde(default)]
    memberships: Vec<Membership>,
    #[serde(default)]
    shared: Vec<Membership>,
    #[serde(default)]
    aggregates: Vec<Aggregate>,
    #[serde(default)]
    collapsed_groups: Vec<Collapse>,
    #[serde(skip)]
    proxies: HashMap<String, Proxy>,
}

struct Proxy {
    text: String,
    layout: TextLayout,
    members: Option<crate::layout::content::Members>,
    show_members: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Aggregate {
    id: String,
    class: Option<String>,
    members: Vec<String>,
    text: Option<String>,
    width: Option<Length>,
    height: Option<Length>,
    text_layout: Option<Box<Metrics>>,
    show_members: Option<bool>,
}
#[derive(Deserialize)]
#[serde(untagged)]
enum Collapse {
    Name(String),
    Object(CollapsedGroup),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CollapsedGroup {
    id: String,
    width: Option<Length>,
    height: Option<Length>,
    text_layout: Option<Box<Metrics>>,
    show_members: Option<bool>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Membership {
    id: String,
    members: Vec<String>,
}
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct TextDefaults {
    text_layout: Option<Metrics>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    id: String,
    class: Option<String>,
    text: Option<String>,
    parent: Option<String>,
    text_layout: Option<Box<Metrics>>,
    #[serde(skip)]
    layout: Option<Box<TextLayout>>,
}
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct NodeDefaults {
    width: Option<Length>,
    height: Option<Length>,
    text_layout: Option<Box<Metrics>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Node {
    id: String,
    class: Option<String>,
    text: Option<String>,
    width: Option<Length>,
    height: Option<Length>,
    text_layout: Option<Box<Metrics>>,
    parent: Option<String>,
    #[serde(skip)]
    layout: Option<Box<TextLayout>>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Edge {
    class: Option<String>,
    label: Option<Box<Label>>,
    source: String,
    target: String,
    #[serde(alias = "from")]
    from_port: Option<Contact>,
    #[serde(alias = "to")]
    to_port: Option<Contact>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Label {
    text: LabelText,
    width: Option<Length>,
    height: Option<Length>,
    text_layout: Option<Box<Metrics>>,
    #[serde(skip)]
    layout: Option<Box<TextLayout>>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum LabelText {
    Lines(Vec<String>),
    Line(String),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Contact {
    side: Face,
    offset: f64,
}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Face {
    Left,
    Right,
    Top,
    Bottom,
}
impl From<&Contact> for Port {
    fn from(v: &Contact) -> Self {
        Self {
            side: match v.side {
                Face::Left => Side::Left,
                Face::Right => Side::Right,
                Face::Top => Side::Top,
                Face::Bottom => Side::Bottom,
            },
            offset: v.offset,
        }
    }
}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Dim {
    X,
    Y,
}
impl From<&Dim> for Axis {
    fn from(v: &Dim) -> Self {
        match v {
            Dim::X => Axis::X,
            Dim::Y => Axis::Y,
        }
    }
}
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
enum Rule {
    Pin {
        id: String,
        x: f64,
        y: f64,
    },
    Align {
        axis: Dim,
        items: Vec<String>,
    },
    Order {
        axis: Dim,
        items: Vec<String>,
    },
    EqualSize {
        items: Vec<String>,
    },
    #[serde(untagged)]
    Arrange(Arrangement),
}
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Options {
    direction: Option<String>,
    routing: Option<String>,
    bundling: Option<String>,
    line_jump: Option<String>,
    jump_radius: Option<f64>,
    columns: Option<usize>,
    node_spacing: Option<f64>,
    rank_spacing: Option<f64>,
    edge_spacing: Option<f64>,
    port_spacing: Option<f64>,
    edge_label_gap: Option<f64>,
    edge_label_clearance: Option<f64>,
    edge_label_end_gap: Option<f64>,
    arrow_size: Option<f64>,
    corner_radius: Option<f64>,
    edge_label_anchor_radius: Option<f64>,
    group_lane_padding: Option<f64>,
    group_lane_limit: Option<usize>,
}
impl Options {
    fn build(&self) -> Result<LayoutOptions, String> {
        let mut o = LayoutOptions::default();
        if let Some(value) = self.direction.as_deref() {
            o.direction = match value {
                "TB" => Direction::TopToBottom,
                "BT" => Direction::BottomToTop,
                "LR" => Direction::LeftToRight,
                "RL" => Direction::RightToLeft,
                _ => return Err("direction must be TB, BT, LR or RL".into()),
            };
        }
        if let Some(value) = self.routing.as_deref() {
            o.routing = match value {
                "orthogonal" => Routing::Orthogonal,
                "straight" => Routing::Straight,
                _ => return Err("routing must be orthogonal or straight".into()),
            };
        }
        if let Some(value) = self.bundling.as_deref() {
            o.bundling = match value {
                "auto" => Bundling::Auto,
                "off" => Bundling::Off,
                _ => return Err("bundling must be auto or off".into()),
            };
        }
        if let Some(style) = self.line_jump.as_deref() {
            o.line_jump = match style {
                "none" => LineJump::None,
                "arc" => LineJump::Arc,
                "gap" => LineJump::Gap,
                _ => return Err("line_jump must be none, arc or gap".into()),
            };
        }
        o.jump_radius = self.jump_radius.unwrap_or(o.jump_radius);
        if let Some(columns) = self.columns {
            o.algorithm = Algorithm::Grid { columns }
        }
        o.node_spacing = self.node_spacing.unwrap_or(o.node_spacing);
        o.rank_spacing = self.rank_spacing.unwrap_or(o.rank_spacing);
        o.edge_spacing = self.edge_spacing.unwrap_or(o.edge_spacing);
        o.port_spacing = self.port_spacing.unwrap_or(o.port_spacing);
        o.edge_label_gap = self.edge_label_gap.unwrap_or(o.edge_label_gap);
        o.edge_label_clearance = self.edge_label_clearance.unwrap_or(o.edge_label_clearance);
        o.edge_label_end_gap = self.edge_label_end_gap.unwrap_or(o.edge_label_end_gap);
        o.arrow_size = self.arrow_size.unwrap_or(o.arrow_size);
        o.corner_radius = self.corner_radius.unwrap_or(o.corner_radius);
        o.edge_label_anchor_radius = self
            .edge_label_anchor_radius
            .unwrap_or(o.edge_label_anchor_radius);
        o.group_lane_padding = self.group_lane_padding.unwrap_or(o.group_lane_padding);
        o.group_lane_limit = self.group_lane_limit.unwrap_or(o.group_lane_limit);
        Ok(o)
    }
}
impl Request {
    fn build(&mut self) -> Result<(Graph, Option<ViewSpec>), LayoutError> {
        self.resolve_styles();
        let mut g = Graph::new();
        for group in &mut self.groups {
            let title = group.measure(self.font_size, &self.group_defaults)?;
            g.add_group_with_title(&group.id, &title)?;
            group.layout = Some(Box::new(title));
        }
        for a in &self.groups {
            if let Some(p) = &a.parent {
                g.set_parent(&a.id, p)?
            }
        }
        // Only original nodes inherit the request's dimensions. Views size their own proxies.
        for a in &mut self.nodes {
            let size = a.measure(self.font_size, &self.node_defaults, &self.style)?;
            g.add_node(&a.id, size.width, size.height)?;
            if let Some(p) = &a.parent {
                g.set_parent(&a.id, p)?
            }
        }
        let mut request_view = self.view.take();
        let mut view = request_view
            .as_mut()
            .map(|v| v.build(&mut g, self))
            .transpose()?;
        self.view = request_view;
        for e in &mut self.edges {
            let id = if let Some(spec) = &mut view {
                let id = spec.add_edge(&mut g, &e.source, &e.target)?;
                if let Some(class) = &e.class {
                    spec.set_edge_class(id, class);
                }
                id
            } else {
                g.add_edge(&e.source, &e.target)?
            };
            if let Some(label) = &mut e.label {
                g.set_edge_label(id, label.build(self.font_size, &self.edge_label_defaults)?)?;
            }
            if e.from_port.is_some() || e.to_port.is_some() {
                g.set_ports(
                    id,
                    e.from_port.as_ref().map(Into::into),
                    e.to_port.as_ref().map(Into::into),
                )?
            }
        }
        for rule in self.constraints.drain(..) {
            match rule {
                Rule::Arrange(layout) => g.arrange(layout)?,
                Rule::Pin { id, x, y } => g.pin(&id, x, y)?,
                Rule::Align { axis, items } => g.align(
                    (&axis).into(),
                    &items.iter().map(String::as_str).collect::<Vec<_>>(),
                )?,
                Rule::Order { axis, items } => g.order(
                    (&axis).into(),
                    &items.iter().map(String::as_str).collect::<Vec<_>>(),
                )?,
                Rule::EqualSize { items } => {
                    g.equal_group_size(&items.iter().map(String::as_str).collect::<Vec<_>>())?
                }
            }
        }
        Ok((g, view))
    }
}

fn resolve(g: &Graph, id: &str) -> Result<NodeId, LayoutError> {
    g.node_id(id)
        .ok_or_else(|| LayoutError::UnknownNode(id.into()))
}

impl View {
    fn build(&mut self, g: &mut Graph, request: &Request) -> Result<ViewSpec, LayoutError> {
        let mut spec = ViewSpec::new();
        for set in &self.memberships {
            let ids = set
                .members
                .iter()
                .map(|id| resolve(g, id))
                .collect::<Result<Vec<_>, _>>()?;
            spec.add_membership(&set.id, &ids)?;
        }
        for item in &self.shared {
            let users = item
                .members
                .iter()
                .map(|id| resolve(g, id))
                .collect::<Result<Vec<_>, _>>()?;
            g.place_shared(resolve(g, &item.id)?, &users)?;
        }
        for item in &self.aggregates {
            let ids = item
                .members
                .iter()
                .map(|id| resolve(g, id))
                .collect::<Result<Vec<_>, _>>()?;
            let proxy = request.proxy(
                &item.id,
                item.text.as_deref().unwrap_or(&item.id),
                item.width,
                item.height,
                item.text_layout.as_deref(),
                item.show_members.unwrap_or(false),
            )?;
            spec.aggregate(&item.id, &ids, proxy.layout.size)?;
            self.proxies.insert(item.id.clone(), proxy);
        }
        for item in &self.collapsed_groups {
            let (id, width, height, metrics, show_members) = match item {
                Collapse::Name(id) => (id, None, None, None, false),
                Collapse::Object(group) => (
                    &group.id,
                    group.width,
                    group.height,
                    group.text_layout.as_deref(),
                    group.show_members.unwrap_or(false),
                ),
            };
            let group = g
                .group_id(id)
                .ok_or_else(|| LayoutError::UnknownGroup(id.clone()))?;
            let text = request.groups[group].text.as_deref().unwrap_or(id);
            let proxy = request.proxy(id, text, width, height, metrics, show_members)?;
            spec.collapse_with_size(group, proxy.layout.size)?;
            self.proxies.insert(id.clone(), proxy);
        }
        if self.proxies.values().any(|p| p.show_members) {
            let roots = crate::view::fold_roots(g, &spec)?;
            let mut folded = vec![Vec::new(); roots.len()];
            for i in 0..request.nodes.len() {
                if let Some(root) = g.groups.members.get(&i).and_then(|&id| roots[id]) {
                    folded[root].push(i);
                }
            }
            for (&id, size) in &mut spec.collapsed {
                let proxy = self.proxies.get_mut(&request.groups[id].id).unwrap();
                *size = proxy.measure_members(request, &folded[id])?;
            }
            for (name, ids, size) in &mut spec.aggregates {
                if g.groups
                    .members
                    .get(&ids[0])
                    .and_then(|&id| roots[id])
                    .is_none()
                {
                    *size = self
                        .proxies
                        .get_mut(name)
                        .unwrap()
                        .measure_members(request, ids)?;
                }
            }
        }
        Ok(spec)
    }
}

mod output;
pub use output::encode;
mod prepared;
pub use prepared::{Drawing, PreparedRequest};

/// Compute one UTF-8 document. Views include mappings back to the request.
pub fn compute(input: &[u8]) -> Result<Vec<u8>, String> {
    PreparedRequest::parse(input)?
        .layout()
        .map_err(|e| e.to_string())?
        .to_json()
}
