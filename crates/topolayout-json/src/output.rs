//! Serialize JSON v1 directly from the drawing, in the original sorted key order.
use crate::Drawing;
use serde::{Serialize, Serializer};
use topolayout::{
    EdgeId, EdgeLabelLayout, EdgeTarget, GroupId, GroupTarget, JumpLayout, LineJump, NodeId, Rect,
    Side, ViewLayout,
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
    segment: usize,
    text: &'a [String],
    width: f64,
    x: f64,
    y: f64,
}

fn label(l: &EdgeLabelLayout) -> Label<'_> {
    Label {
        anchor: [l.anchor.x, l.anchor.y],
        height: l.bounds.height,
        leader: l.leader().map(|line| line.map(|p| [p.x, p.y])),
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

impl Drawing<'_> {
    pub(super) fn output(&self, include_jumps: bool) -> impl Serialize + '_ {
        let r = self.geometry();
        Document {
            edges: Seq(r.edges.iter().map(|e| Edge {
                id: e.id,
                label: e.label.as_deref().map(label),
                points: Seq(e.points.iter().map(|p| [p.x, p.y])),
                source: self.node_name(e.source),
                target: self.node_name(e.target),
            })),
            groups: Seq(r.groups.iter().map(|g| {
                bounds(
                    Some((self.group_name(g.id), self.group_text(g.id))),
                    g.bounds,
                )
            })),
            height: r.height,
            jumps: include_jumps.then(|| Seq(r.jumps.iter().map(jump))),
            nodes: Seq(r
                .nodes
                .iter()
                .map(|n| bounds(Some((self.node_name(n.id), self.node_text(n.id))), n.bounds))),
            version: 1,
            view: self.view().map(view),
            width: r.width,
        }
    }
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
