//! Public graph builder, layout settings and output types.
mod constraints;
pub use constraints::*;
mod engine;
pub use engine::*;
mod groups;
mod labels;
mod view;
use crate::{Point, Rect, Size, layout};
pub use groups::*;
pub use labels::*;
use std::{collections::HashMap, fmt};
pub use view::*;

/// Index into the output node array.
pub type NodeId = usize;
/// Index into the output edge array, including loops and parallel links.
pub type EdgeId = usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Main flow axis. Node dimensions are always in final drawing coordinates.
pub enum Direction {
    TopToBottom,
    BottomToTop,
    LeftToRight,
    RightToLeft,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Orthogonal reserves channels. Straight may pass through other nodes.
pub enum Routing {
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
}
impl Default for LayoutOptions {
    fn default() -> Self {
        Self {
            direction: Direction::TopToBottom,
            algorithm: Algorithm::Layered,
            routing: Routing::Orthogonal,
            bundling: Bundling::Auto,
            line_jump: LineJump::default(),
            jump_radius: 5.,
            node_spacing: 60.,
            rank_spacing: 72.,
            edge_spacing: 16.,
            port_spacing: 16.,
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
    pub source: NodeId,
    pub target: NodeId,
    /// Boundary contacts and bends in original edge order.
    pub points: Vec<Point>,
    /// Text and final placement, present only on labeled edges.
    pub label: Option<Box<EdgeLabelLayout>>,
}
#[derive(Debug, PartialEq, Clone, Default)]
/// Complete geometry in top-left coordinates, in insertion order.
pub struct LayoutResult {
    pub groups: Vec<GroupLayout>,
    pub width: f64,
    pub height: f64,
    pub nodes: Vec<NodeLayout>,
    pub edges: Vec<EdgeLayout>,
    /// Optional decorations sorted by edge, segment and distance from its start.
    pub jumps: Vec<JumpLayout>,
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
    /// Start an empty graph.
    pub fn new() -> Self {
        Self::default()
    }
    /// Look up an insertion index without cloning the key.
    pub fn node_id(&self, name: &str) -> Option<NodeId> {
        self.names.get(name).copied()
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
    /// Connect existing nodes. Duplicates, reverse links and self-loops are distinct.
    pub fn add_edge(&mut self, source: &str, target: &str) -> Result<EdgeId, LayoutError> {
        let find = |s: &str| {
            self.node_id(s)
                .ok_or_else(|| LayoutError::UnknownNode(s.into()))
        };
        self.add_edge_by_id(find(source)?, find(target)?)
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
        let pair = (source, target);
        let id = self.edges.len();
        self.edges.push(pair);
        Ok(id)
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
            options.jump_radius,
        ]
        .iter()
        .all(|x| x.is_finite() && *x > 0.)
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
        self.validate_options(options)?;
        let result = if self.groups.parents.is_empty() {
            layout::solve(self, options, custom)
        } else {
            crate::compound::solve(self, options, custom)
        }?;
        result
            .with_jumps(options)
            .with_labels(self, custom.is_some())
    }
}
