//! Serialize JSON v1 directly from the drawing, in the original sorted key order.
use crate::Drawing;
use serde::{Serialize, Serializer};
use topolayout::{
    EdgeId, EdgeLabelLayout, EdgeTarget, Endpoint, GroupId, GroupTarget, JumpLayout, LayoutOptions,
    LayoutResult, LineJump, NodeId, Rect, Side, TextLayout, ViewLayout,
};

// Each iterator borrows a slice. Cloning its cursor lets Serde consume one
// record at a time, even when a drawing has hundreds of thousands of jumps.
struct Seq<I>(I);

impl<I> Serialize for Seq<I>
where
    I: Iterator + Clone,
    I::Item: Serialize,
{
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.clone())
    }
}

#[derive(Serialize)]
struct Document<Edges, Groups, Jumps, Nodes, View> {
    edges: Edges,
    groups: Groups,
    height: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    jumps: Option<Jumps>,
    nodes: Nodes,
    version: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    view: Option<View>,
    width: f64,
}

#[derive(Serialize)]
struct Bounds<'a> {
    height: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lines: Option<&'a [String]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<&'a str>,
    width: f64,
    x: f64,
    y: f64,
}

fn bounds<'a>(name: Option<(&'a str, &'a str)>, b: Rect) -> Bounds<'a> {
    let (id, text) = name.unzip();
    Bounds {
        height: b.height,
        id,
        lines: None,
        text: text.filter(|&s| Some(s) != id),
        width: b.width,
        x: b.x,
        y: b.y,
    }
}

#[derive(Serialize)]
struct Edge<'a, Points> {
    id: EdgeId,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<Label<'a>>,
    points: Points,
    source: &'a str,
    target: &'a str,
}

#[derive(Serialize)]
struct Label<'a> {
    anchor: [f64; 2],
    height: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    leader: Option<[[f64; 2]; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lines: Option<&'a [String]>,
    segment: usize,
    text: &'a [String],
    width: f64,
    x: f64,
    y: f64,
}

fn wrapped(layout: Option<&TextLayout>) -> Option<&[String]> {
    layout.filter(|l| l.wrapped).map(|l| l.lines.as_slice())
}

fn label<'a>(l: &'a EdgeLabelLayout, layout: Option<&'a TextLayout>) -> Label<'a> {
    Label {
        anchor: [l.anchor.x, l.anchor.y],
        height: l.bounds.height,
        leader: l.leader().map(|line| line.map(|p| [p.x, p.y])),
        lines: wrapped(layout),
        segment: l.segment,
        text: &l.text,
        width: l.bounds.width,
        x: l.bounds.x,
        y: l.bounds.y,
    }
}

#[derive(Serialize)]
struct Jump {
    center: [f64; 2],
    edge: EdgeId,
    radius: f64,
    segment: usize,
    side: &'static str,
    style: &'static str,
}

fn jump(j: &JumpLayout) -> Jump {
    Jump {
        center: [j.center.x, j.center.y],
        edge: j.edge,
        radius: j.radius,
        segment: j.segment,
        side: match j.side {
            Side::Left => "left",
            Side::Right => "right",
            Side::Top => "top",
            Side::Bottom => "bottom",
        },
        style: if j.style == LineJump::Arc {
            "arc"
        } else {
            "gap"
        },
    }
}

/// Encode an existing non-projected layout. Supply IDs in graph insertion order.
/// For a prepared JSON request, [Drawing::to_json] also preserves its display data and view.
pub fn encode(
    layout: &LayoutResult,
    options: &LayoutOptions,
    node_ids: &[&str],
    group_ids: &[&str],
) -> Result<Vec<u8>, String> {
    if node_ids.len() != layout.nodes.len()
        || group_ids.len() != layout.groups.len()
        || layout
            .edges
            .iter()
            .any(|e| e.source.max(e.target) >= node_ids.len() + group_ids.len())
    {
        return Err("expected node and group IDs for a non-projected layout".into());
    }
    serialize(
        layout,
        options,
        |i| (node_ids[i], node_ids[i], None),
        |i| (group_ids[i], group_ids[i]),
        |_| None,
        None,
    )
}

pub(super) fn encode_drawing(
    drawing: &Drawing<'_>,
    options: &LayoutOptions,
) -> Result<Vec<u8>, String> {
    serialize(
        drawing.geometry(),
        options,
        |i| {
            (
                drawing.node_name(i),
                drawing.node_text(i),
                drawing.node_layout(i),
            )
        },
        |i| (drawing.group_name(i), drawing.group_text(i)),
        |i| drawing.edge_layout(i),
        drawing.view(),
    )
}

fn serialize<'a>(
    r: &'a LayoutResult,
    options: &LayoutOptions,
    node: impl Fn(NodeId) -> (&'a str, &'a str, Option<&'a TextLayout>) + Copy,
    group: impl Fn(GroupId) -> (&'a str, &'a str) + Copy,
    caption: impl Fn(EdgeId) -> Option<&'a TextLayout> + Copy,
    projection: Option<&'a ViewLayout>,
) -> Result<Vec<u8>, String> {
    let endpoint = |id| match r.endpoint(id) {
        Endpoint::Node(i) => node(i).0,
        Endpoint::Group(i) => group(i).0,
        Endpoint::Region(set) => &projection.unwrap().regions[set].name,
    };
    let doc = Document {
        edges: Seq(r.edges.iter().map(|e| Edge {
            id: e.id,
            label: e.label.as_deref().map(|l| label(l, caption(e.id))),
            points: Seq(e.points.iter().map(|p| [p.x, p.y])),
            source: endpoint(e.source),
            target: endpoint(e.target),
        })),
        groups: Seq(r.groups.iter().map(|g| bounds(Some(group(g.id)), g.bounds))),
        height: r.height,
        jumps: (options.line_jump != LineJump::None).then(|| Seq(r.jumps.iter().map(jump))),
        nodes: Seq(r.nodes.iter().map(|n| {
            let (id, text, layout) = node(n.id);
            let mut b = bounds(Some((id, text)), n.bounds);
            b.lines = wrapped(layout);
            b
        })),
        version: 1,
        view: projection.map(view),
        width: r.width,
    };
    serde_json::to_vec(&doc).map_err(|e| e.to_string())
}

#[derive(Serialize)]
struct View<Bundles, Origins, Regions> {
    bundles: Bundles,
    layers: Layers,
    origins: Origins,
    regions: Regions,
}

#[derive(Serialize)]
struct Bundle<'a> {
    edges: &'a [EdgeId],
    end: [f64; 2],
    start: [f64; 2],
}

#[derive(Serialize)]
struct Layers {
    flows: u8,
    groups: u8,
    labels: u8,
    links: u8,
    nodes: u8,
    regions: u8,
}

#[derive(Serialize)]
struct Origins<'a, EdgeMap, GroupMap> {
    collapsed_groups: &'a [Vec<GroupId>],
    edge_map: EdgeMap,
    edges: &'a [Vec<EdgeId>],
    group_map: GroupMap,
    groups: &'a [GroupId],
    internal_edges: &'a [Vec<EdgeId>],
    node_map: &'a [NodeId],
    nodes: &'a [Vec<NodeId>],
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum Target {
    Edge(EdgeId),
    Group(GroupId),
    Node(NodeId),
}

#[derive(Serialize)]
struct Region<'a, Areas, Members> {
    anchor: Option<&'a str>,
    areas: Areas,
    id: &'a str,
    members: Members,
    z: i32,
}

fn view(v: &ViewLayout) -> impl Serialize + '_ {
    let o = &v.origins;
    let name = |id: NodeId| v.node_names[id].as_str();
    View {
        bundles: Seq(v.bundles.iter().map(|b| Bundle {
            edges: &b.edges,
            end: [b.end.x, b.end.y],
            start: [b.start.x, b.start.y],
        })),
        layers: Layers {
            flows: 40,
            groups: 10,
            labels: 60,
            links: 30,
            nodes: 50,
            regions: 20,
        },
        origins: Origins {
            collapsed_groups: &o.collapsed_groups,
            edge_map: Seq(o.edge_map.iter().map(|&t| match t {
                EdgeTarget::Visible(i) => Target::Edge(i),
                EdgeTarget::Internal(i) => Target::Node(i),
            })),
            edges: &o.edges,
            group_map: Seq(o.group_map.iter().map(|&t| match t {
                GroupTarget::Visible(i) => Target::Group(i),
                GroupTarget::Collapsed(i) => Target::Node(i),
            })),
            groups: &o.groups,
            internal_edges: &o.internal_edges,
            node_map: &o.node_map,
            nodes: &o.nodes,
        },
        regions: Seq(v.regions.iter().map(move |r| Region {
            anchor: r.anchor.map(name),
            areas: Seq(r.areas.iter().map(|&b| bounds(None, b))),
            id: &r.name,
            members: Seq(r.members.iter().copied().map(name)),
            z: r.z,
        })),
    }
}
