//! Public graph builder, layout settings and output types.
mod arrangement;
pub use arrangement::*;
mod constraints;
pub use constraints::*;
mod engine;
pub use engine::*;
mod groups;
mod labels;
mod text;
mod view;
use crate::{Point, Rect, Size, layout};
pub use groups::*;
pub use labels::*;
use std::{collections::HashMap, fmt};
pub use text::*;
pub use view::*;

/// Index into the output node array.
pub type NodeId = usize;
/// Index into the output edge array, including loops and parallel links.
pub type EdgeId = usize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
/// Main flow axis. Node dimensions are always in final drawing coordinates.
pub enum Direction {
    #[default]
    TopToBottom,
    BottomToTop,
    LeftToRight,
    RightToLeft,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
/// Orthogonal reserves channels. Straight may pass through other nodes.
pub enum Routing {
    #[default]
    Orthogonal,
    Straight,
}

/// Orthogonal routing can share trunks without losing individual edges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bundling {
    #[default]
    Auto,
    Off,
}

/// Orthogonal crossings use arcs by default, with gaps where arcs do not fit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineJump {
    None,
    #[default]
    Arc,
    Gap,
}

/// Render a semicircle or a gap on one visible edge, keeping its polyline intact.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JumpLayout {
    pub edge: EdgeId,
    /// Index of the first point of the decorated segment.
    pub segment: usize,
    pub center: Point,
    pub radius: f64,
    pub style: LineJump,
    /// Screen side towards which the semicircle bulges. Ignored for gaps.
    pub side: Side,
}

/// A quarter circle replacing one right-angle bend in a rendered path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CornerLayout {
    pub edge: EdgeId,
    /// Index of the original bend in `EdgeLayout::points`.
    pub point: usize,
    pub start: Point,
    pub end: Point,
    pub radius: f64,
    /// Sweep in screen coordinates, where y increases downwards.
    pub clockwise: bool,
}

/// A label next to a routed edge, in drawing coordinates.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeLabelLayout {
    pub edge: EdgeId,
    /// Lines in display order. Empty for manually placed rectangles.
    pub text: Vec<String>,
    /// Index of the segment starting at `points[segment]`.
    pub segment: usize,
    /// Attachment point on that segment.
    pub anchor: Point,
    /// Preferred distance to the segment. Displaced labels can be farther away.
    pub gap: f64,
    pub bounds: Rect,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
/// Positive finite distances in caller units. Defaults are 60 between nodes, 72 between ranks and 16 for edges and ports.
pub struct LayoutOptions {
    pub algorithm: Algorithm,
    pub direction: Direction,
    pub routing: Routing,
    pub bundling: Bundling,
    pub line_jump: LineJump,
    pub jump_radius: f64,
    pub node_spacing: f64,
    pub rank_spacing: f64,
    pub edge_spacing: f64,
    pub port_spacing: f64,
    /// Preferred distance between a label box and its own line segment.
    pub edge_label_gap: f64,
    /// Clearance around a label for other segments, nodes and labels.
    pub edge_label_clearance: f64,
    /// Space reserved at each end of a labeled span for edge contacts.
    pub edge_label_end_gap: f64,
    /// Arrowhead length and width, also reserved at route ends.
    pub arrow_size: f64,
    /// Preferred radius of orthogonal bends. Zero keeps square corners.
    pub corner_radius: f64,
    /// Prefer attachment points this far from other routes.
    pub edge_label_anchor_radius: f64,
    /// Additional group padding per turning lane, in multiples of edge spacing.
    pub group_lane_padding: f64,
    /// Maximum number of turning lanes that increase group padding.
    pub group_lane_limit: usize,
}
impl Default for LayoutOptions {
    fn default() -> Self {
        Self {
            direction: Direction::default(),
            algorithm: Algorithm::default(),
            routing: Routing::default(),
            bundling: Bundling::default(),
            line_jump: LineJump::default(),
            jump_radius: 5.,
            node_spacing: 60.,
            rank_spacing: 72.,
            edge_spacing: 16.,
            port_spacing: 16.,
            edge_label_gap: 1.,
            edge_label_clearance: 3.,
            edge_label_end_gap: 12.,
            arrow_size: 8.,
            corner_radius: 8.,
            edge_label_anchor_radius: 7.,
            group_lane_padding: 0.5,
            group_lane_limit: 8,
        }
    }
}
impl LayoutOptions {
    pub fn line_jump(mut self, style: LineJump) -> Self {
        self.line_jump = style;
        self
    }
    pub fn jump_radius(mut self, radius: f64) -> Self {
        self.jump_radius = radius;
        self
    }
    pub fn bundling(mut self, mode: Bundling) -> Self {
        self.bundling = mode;
        self
    }
    pub fn direction(mut self, v: Direction) -> Self {
        self.direction = v;
        self
    }
    pub fn routing(mut self, v: Routing) -> Self {
        self.routing = v;
        self
    }
    pub fn node_spacing(mut self, v: f64) -> Self {
        self.node_spacing = v;
        self
    }
    pub fn rank_spacing(mut self, v: f64) -> Self {
        self.rank_spacing = v;
        self
    }
    pub fn edge_spacing(mut self, v: f64) -> Self {
        self.edge_spacing = v;
        self
    }
    pub fn port_spacing(mut self, v: f64) -> Self {
        self.port_spacing = v;
        self
    }
    pub fn edge_label_gap(mut self, v: f64) -> Self {
        self.edge_label_gap = v;
        self
    }
    pub fn edge_label_clearance(mut self, v: f64) -> Self {
        self.edge_label_clearance = v;
        self
    }
    pub fn edge_label_end_gap(mut self, v: f64) -> Self {
        self.edge_label_end_gap = v;
        self
    }
    pub fn arrow_size(mut self, value: f64) -> Self {
        self.arrow_size = value;
        self
    }
    pub fn corner_radius(mut self, value: f64) -> Self {
        self.corner_radius = value;
        self
    }
    pub fn edge_label_anchor_radius(mut self, value: f64) -> Self {
        self.edge_label_anchor_radius = value;
        self
    }
    pub fn group_lane_padding(mut self, value: f64) -> Self {
        self.group_lane_padding = value;
        self
    }
    pub fn group_lane_limit(mut self, value: usize) -> Self {
        self.group_lane_limit = value;
        self
    }
    pub(crate) fn label_span(&self, size: Size, horizontal: bool) -> f64 {
        let span = if horizontal { size.width } else { size.height };
        span + 2. * self.edge_label_end_gap
    }
}

#[derive(Debug, PartialEq, Clone)]
/// A node and its enclosing rectangle.
pub struct NodeLayout {
    pub id: NodeId,
    pub bounds: Rect,
}
#[derive(Debug, PartialEq, Clone)]
/// An original connection with its complete route.
pub struct EdgeLayout {
    pub id: EdgeId,
    /// Resolve with [LayoutResult::endpoint]. Node indices are unchanged.
    pub source: usize,
    /// Resolve with [LayoutResult::endpoint]. Node indices are unchanged.
    pub target: usize,
    /// Boundary contacts and bends in original edge order.
    pub points: Vec<Point>,
    /// Text and final placement, present only on labeled edges.
    pub label: Option<Box<EdgeLabelLayout>>,
}
#[derive(Debug, PartialEq, Clone, Default)]
/// Complete geometry in top-left coordinates, in insertion order.
pub struct LayoutResult {
    /// Settings used for this geometry, including later label and corner placement.
    pub options: LayoutOptions,
    pub groups: Vec<GroupLayout>,
    pub width: f64,
    pub height: f64,
    pub nodes: Vec<NodeLayout>,
    pub edges: Vec<EdgeLayout>,
    /// Optional decorations sorted by edge, segment and distance from its start.
    pub jumps: Vec<JumpLayout>,
}

/// The rectangle or visible region touched by an edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endpoint {
    Node(NodeId),
    Group(GroupId),
    Region(MembershipId),
}

impl LayoutResult {
    /// Resolve a source or target index in this drawing.
    pub fn endpoint(&self, id: usize) -> Endpoint {
        if id < self.nodes.len() {
            Endpoint::Node(id)
        } else if id < self.nodes.len() + self.groups.len() {
            Endpoint::Group(id - self.nodes.len())
        } else {
            Endpoint::Region(id - self.nodes.len() - self.groups.len())
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
#[non_exhaustive]
/// Graph construction, layout budget or numerical error.
pub enum LayoutError {
    UnknownEdge(EdgeId),
    UnknownNodeId(NodeId),
    InvalidPort,
    InvalidAggregate,
    ConstraintConflict,
    InvalidGrid,
    GroupCycle,
    UnknownGroup(String),
    DuplicateNode(String),
    UnknownNode(String),
    InvalidSize,
    InvalidSpacing,
    TooManyWaypoints,
    Unroutable(EdgeId),
    NumericOverflow,
}
impl fmt::Display for LayoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use LayoutError::*;
        match self {
            UnknownEdge(id) => write!(f, "unknown edge {id}"),
            UnknownNodeId(id) => write!(f, "unknown node index {id}"),
            InvalidAggregate => write!(
                f,
                "aggregation requires disjoint nonempty sets of siblings with unique names"
            ),
            InvalidPort => f.write_str("port offsets must be between 0 and 1"),
            ConstraintConflict => f.write_str("unable to satisfy placement constraints"),
            InvalidGrid => f.write_str("grid requires at least one column"),
            GroupCycle => f.write_str("group containment would create a cycle"),
            UnknownGroup(name) => write!(f, "unknown group {name:?}"),
            DuplicateNode(name) => write!(f, "name already in use: {name:?}"),
            UnknownNode(name) => write!(f, "unknown node {name:?}"),
            InvalidSize => f.write_str("dimensions must be positive and finite"),
            InvalidSpacing => f.write_str("spacing must be positive and finite"),
            TooManyWaypoints => f.write_str("component needs more than 200000 intermediate slots"),
            Unroutable(id) => write!(f, "cannot route edge {id}"),
            NumericOverflow => f.write_str("geometry exceeds coordinate precision"),
        }
    }
}
impl std::error::Error for LayoutError {}

/// Mutable builder. IDs are zero-based insertion indices and never change.
#[derive(Default, Debug, Clone)]
pub struct Graph {
    pub(crate) affinity: Vec<usize>,
    pub(crate) rules: Vec<Rule>,
    pub(crate) ports: std::collections::BTreeMap<EdgeId, [Option<Port>; 2]>,
    pub(crate) labels: std::collections::BTreeMap<EdgeId, EdgeLabel>,
    pub(crate) groups: Hierarchy,
    pub(crate) names: HashMap<String, NodeId>,
    pub(crate) sizes: Vec<Size>,
    pub(crate) edges: Vec<(NodeId, NodeId)>,
}
impl Graph {
    /// Dimensions for nodes without a measured size.
    pub const DEFAULT_NODE_SIZE: Size = Size {
        width: 96.,
        height: 40.,
    };

    /// Start an empty graph.
    pub fn new() -> Self {
        Self::default()
    }
    /// Look up an insertion index without cloning the key.
    pub fn node_id(&self, name: &str) -> Option<NodeId> {
        self.names.get(name).copied()
    }
    /// Add a node with the fixed [default size](Self::DEFAULT_NODE_SIZE).
    pub fn add_default_node(&mut self, name: impl Into<String>) -> Result<NodeId, LayoutError> {
        let size = Self::DEFAULT_NODE_SIZE;
        self.add_node(name, size.width, size.height)
    }
    /// Add a uniquely named rectangle with positive finite dimensions.
    pub fn add_node(
        &mut self,
        name: impl Into<String>,
        width: f64,
        height: f64,
    ) -> Result<NodeId, LayoutError> {
        let name = name.into();
        if ![width, height].iter().all(|x| x.is_finite() && *x > 0.) {
            return Err(LayoutError::InvalidSize);
        }
        if self.names.contains_key(&name) || self.group_id(&name).is_some() {
            return Err(LayoutError::DuplicateNode(name));
        }
        let id = self.sizes.len();
        self.names.insert(name, id);
        self.sizes.push(Size { width, height });
        Ok(id)
    }
    // Count groups backwards so adding nodes cannot change existing references.
    fn item_id(&self, name: &str) -> Result<usize, LayoutError> {
        self.node_id(name)
            .or_else(|| self.group_id(name).map(|i| !i))
            .ok_or_else(|| LayoutError::UnknownNode(name.into()))
    }
    /// Connect nodes or groups by name. A group contact lies on its frame.
    pub fn add_edge(&mut self, source: &str, target: &str) -> Result<EdgeId, LayoutError> {
        Ok(self.push_edge(self.item_id(source)?, self.item_id(target)?))
    }
    /// Use the indices returned by add_node to avoid name lookup on each connection.
    pub fn add_edge_by_id(
        &mut self,
        source: NodeId,
        target: NodeId,
    ) -> Result<EdgeId, LayoutError> {
        for id in [source, target] {
            if id >= self.sizes.len() {
                return Err(LayoutError::UnknownNodeId(id));
            }
        }
        Ok(self.push_edge(source, target))
    }
    pub(crate) fn push_edge(&mut self, source: usize, target: usize) -> EdgeId {
        let id = self.edges.len();
        self.edges.push((source, target));
        id
    }
    /// Compute a top-down orthogonal layout with default spacing and arc jumps.
    pub fn layout(&self) -> Result<LayoutResult, LayoutError> {
        self.layout_with(&LayoutOptions::default())
    }
    /// Compute new geometry without changing this graph. Long edges share a budget of 200,000 intermediate slots per component.
    pub fn layout_with(&self, options: &LayoutOptions) -> Result<LayoutResult, LayoutError> {
        self.compute(options, None)
    }
    fn validate_options(&self, options: &LayoutOptions) -> Result<(), LayoutError> {
        if ![
            options.node_spacing,
            options.rank_spacing,
            options.edge_spacing,
            options.port_spacing,
            options.edge_label_gap,
            options.edge_label_clearance,
            options.edge_label_end_gap,
            options.jump_radius,
            options.arrow_size,
        ]
        .iter()
        .all(|x| x.is_finite() && *x > 0.)
            || ![
                options.corner_radius,
                options.edge_label_anchor_radius,
                options.group_lane_padding,
            ]
            .iter()
            .all(|x| x.is_finite() && *x >= 0.)
        {
            return Err(LayoutError::InvalidSpacing);
        }
        if options.algorithm == (Algorithm::Grid { columns: 0 }) {
            return Err(LayoutError::InvalidGrid);
        }
        Ok(())
    }
    fn compute(
        &self,
        options: &LayoutOptions,
        custom: Option<&dyn LayoutAlgorithm>,
    ) -> Result<LayoutResult, LayoutError> {
        self.place(options, custom)?
            .with_jumps(options)
            .with_labels(self, custom.is_some())
    }
    pub(crate) fn place(
        &self,
        options: &LayoutOptions,
        custom: Option<&dyn LayoutAlgorithm>,
    ) -> Result<LayoutResult, LayoutError> {
        self.validate_options(options)?;
        if self.groups.parents.is_empty() {
            layout::solve(self, options, custom)
        } else {
            crate::compound::solve(self, options, custom)
        }
    }
}
