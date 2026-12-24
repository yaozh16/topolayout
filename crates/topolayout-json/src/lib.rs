//! Shared, versioned JSON boundary. Keep serialization outside the geometry SDK.
use serde::Deserialize;
use topolayout::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    // Only image exporters interpret presentation data.
    #[serde(rename = "style")]
    _style: Option<serde::de::IgnoredAny>,
    #[serde(default)]
    version: Option<u32>,
    view: Option<View>,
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
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Aggregate {
    id: String,
    members: Vec<String>,
    width: Option<f64>,
    height: Option<f64>,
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
    width: Option<f64>,
    height: Option<f64>,
    show_members: Option<bool>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Membership {
    id: String,
    members: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    id: String,
    text: Option<String>,
    parent: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Node {
    id: String,
    text: Option<String>,
    width: f64,
    height: f64,
    parent: Option<String>,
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
    width: Option<f64>,
    height: Option<f64>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum LabelText {
    Lines(Vec<String>),
    Line(String),
}

impl Label {
    fn build(&self) -> EdgeLabel {
        let lines = match &self.text {
            LabelText::Line(line) => std::slice::from_ref(line),
            LabelText::Lines(lines) => lines.as_slice(),
        };
        let mut label = EdgeLabel::new(lines);
        if let Some(w) = self.width {
            label.size.width = w;
        }
        if let Some(h) = self.height {
            label.size.height = h;
        }
        label
    }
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
    Pin { id: String, x: f64, y: f64 },
    Align { axis: Dim, items: Vec<String> },
    Order { axis: Dim, items: Vec<String> },
    EqualSize { items: Vec<String> },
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
}
impl Options {
    fn build(&self) -> Result<LayoutOptions, String> {
        let mut o = LayoutOptions::default();
        o.direction = match self.direction.as_deref().unwrap_or("TB") {
            "TB" => Direction::TopToBottom,
            "BT" => Direction::BottomToTop,
            "LR" => Direction::LeftToRight,
            "RL" => Direction::RightToLeft,
            _ => return Err("direction must be TB, BT, LR or RL".into()),
        };
        o.routing = match self.routing.as_deref().unwrap_or("orthogonal") {
            "orthogonal" => Routing::Orthogonal,
            "straight" => Routing::Straight,
            _ => return Err("routing must be orthogonal or straight".into()),
        };
        o.bundling = match self.bundling.as_deref().unwrap_or("auto") {
            "auto" => Bundling::Auto,
            "off" => Bundling::Off,
            _ => return Err("bundling must be auto or off".into()),
        };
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
        Ok(o)
    }
}
impl Request {
    fn build(&self) -> Result<Graph, LayoutError> {
        let mut g = Graph::new();
        for a in &self.groups {
            g.add_group(&a.id)?;
        }
        for a in &self.groups {
            if let Some(p) = &a.parent {
                g.set_parent(&a.id, p)?
            }
        }
        for a in &self.nodes {
            g.add_node(&a.id, a.width, a.height)?;
            if let Some(p) = &a.parent {
                g.set_parent(&a.id, p)?
            }
        }
        for e in &self.edges {
            let id = g.add_edge(&e.source, &e.target)?;
            if let Some(label) = &e.label {
                g.set_edge_label(id, label.build())?;
            }
            if e.from_port.is_some() || e.to_port.is_some() {
                g.set_ports(
                    id,
                    e.from_port.as_ref().map(Into::into),
                    e.to_port.as_ref().map(Into::into),
                )?
            }
        }
        for rule in &self.constraints {
            match rule {
                Rule::Pin { id, x, y } => g.pin(id, *x, *y)?,
                Rule::Align { axis, items } => g.align(
                    axis.into(),
                    &items.iter().map(String::as_str).collect::<Vec<_>>(),
                )?,
                Rule::Order { axis, items } => g.order(
                    axis.into(),
                    &items.iter().map(String::as_str).collect::<Vec<_>>(),
                )?,
                Rule::EqualSize { items } => {
                    g.equal_group_size(&items.iter().map(String::as_str).collect::<Vec<_>>())?
                }
            }
        }
        Ok(g)
    }
}

fn resolve(g: &Graph, id: &str) -> Result<NodeId, LayoutError> {
    g.node_id(id)
        .ok_or_else(|| LayoutError::UnknownNode(id.into()))
}

fn proxy_size(width: Option<f64>, height: Option<f64>) -> Size {
    Size {
        width: width.unwrap_or(ViewSpec::DEFAULT_PROXY_SIZE.width),
        height: height.unwrap_or(ViewSpec::DEFAULT_PROXY_SIZE.height),
    }
}

impl View {
    fn build(&self, g: &mut Graph) -> Result<ViewSpec, LayoutError> {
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
            spec.aggregate(&item.id, &ids, proxy_size(item.width, item.height))?;
        }
        for item in &self.collapsed_groups {
            let (id, size) = match item {
                Collapse::Name(id) => (id, ViewSpec::DEFAULT_PROXY_SIZE),
                Collapse::Object(group) => (&group.id, proxy_size(group.width, group.height)),
            };
            let group = g
                .group_id(id)
                .ok_or_else(|| LayoutError::UnknownGroup(id.clone()))?;
            spec.collapse_with_size(group, size)?;
        }
        Ok(spec)
    }
}

mod output;
mod prepared;
pub use prepared::{Drawing, PreparedRequest};

/// Compute one UTF-8 document. Views include mappings back to the request.
pub fn compute(input: &[u8]) -> Result<Vec<u8>, String> {
    PreparedRequest::parse(input)?
        .layout()
        .map_err(|e| e.to_string())?
        .to_json()
}
