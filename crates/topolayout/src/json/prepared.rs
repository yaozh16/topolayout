//! Prepare a JSON graph once and keep output encoding separate from layout.
use super::{
    EdgeId, EdgeTarget, Graph, GroupId, LayoutError, LayoutOptions, LayoutResult, NodeId, Proxy,
    Request, StyleSelector, TextLayout, ViewLayout, ViewSpec,
};
use serde::Deserialize;

/// A graph, view and options shared by independent layout calls.
pub struct PreparedRequest {
    request: Request,
    graph: Graph,
    options: LayoutOptions,
    view: Option<ViewSpec>,
}

/// A layout with the names of the visible nodes and groups.
pub struct Drawing<'a> {
    prepared: &'a PreparedRequest,
    result: Geometry,
}

enum Geometry {
    Graph(Box<LayoutResult>),
    View(Box<ViewLayout>),
}

impl PreparedRequest {
    /// Build the SDK graph and resolve the names in a JSON v1 request.
    pub fn parse(input: &[u8]) -> Result<Self, String> {
        Self::prepare(serde_json::from_slice(input).map_err(|e| e.to_string())?)
    }

    /// Prepare an in-memory JSON request without encoding it as UTF-8 first.
    pub fn from_value(input: &serde_json::Value) -> Result<Self, String> {
        Self::prepare(Request::deserialize(input).map_err(|e| e.to_string())?)
    }

    fn prepare(mut request: Request) -> Result<Self, String> {
        if request.version.unwrap_or(1) != 1 {
            return Err("unsupported schema version".into());
        }
        let (graph, view) = request.build().map_err(|e| e.to_string())?;
        let options = request.options.build()?;
        Ok(Self {
            request,
            graph,
            options,
            view,
        })
    }

    /// Core inputs for applications that run the layout themselves.
    pub fn graph(&self) -> &Graph {
        &self.graph
    }

    pub fn options(&self) -> &LayoutOptions {
        &self.options
    }

    pub fn view_spec(&self) -> Option<&ViewSpec> {
        self.view.as_ref()
    }

    /// Solve the graph without rebuilding it or serializing intermediate results.
    pub fn layout(&self) -> Result<Drawing<'_>, LayoutError> {
        let result = match &self.view {
            Some(view) => Geometry::View(Box::new(self.graph.layout_view(view, &self.options)?)),
            None => Geometry::Graph(Box::new(self.graph.layout_with(&self.options)?)),
        };
        Ok(Drawing {
            prepared: self,
            result,
        })
    }
}

impl Drawing<'_> {
    /// Geometry for the visible graph, including any aggregation or collapse.
    pub fn geometry(&self) -> &LayoutResult {
        match &self.result {
            Geometry::Graph(layout) => layout,
            Geometry::View(view) => &view.geometry,
        }
    }

    /// The projection and its regions, if the request specified a view.
    pub fn view(&self) -> Option<&ViewLayout> {
        match &self.result {
            Geometry::Graph(_) => None,
            Geometry::View(view) => Some(view),
        }
    }

    /// Resolve a node index from this drawing's geometry.
    pub fn node_name(&self, id: NodeId) -> &str {
        match self.view() {
            Some(view) => &view.node_names[id],
            None => &self.prepared.request.nodes[id].id,
        }
    }

    /// Resolve a group index from this drawing's geometry.
    pub fn group_name(&self, id: GroupId) -> &str {
        match self.view() {
            Some(view) => &view.group_names[id],
            None => &self.prepared.request.groups[id].id,
        }
    }

    /// The input ID and display text for a node referenced by the origin map.
    pub fn original_node(&self, id: NodeId) -> (&str, &str) {
        let node = &self.prepared.request.nodes[id];
        (&node.id, node.text.as_deref().unwrap_or(&node.id))
    }

    /// Precomputed lines for an original node, including members of a proxy.
    pub fn original_node_layout(&self, id: NodeId) -> Option<&TextLayout> {
        self.prepared.request.nodes[id].layout.as_deref()
    }

    /// Measured text for a visible node. Proxies have independent labels.
    pub fn node_layout(&self, id: NodeId) -> Option<&TextLayout> {
        if let Some(proxy) = self.proxy(id) {
            return Some(&proxy.layout);
        }
        let original = match self.view() {
            None => id,
            Some(view) => self.prepared.graph.node_id(&view.node_names[id])?,
        };
        self.original_node_layout(original)
    }

    fn proxy(&self, id: NodeId) -> Option<&Proxy> {
        self.prepared
            .request
            .view
            .as_ref()?
            .proxies
            .get(self.node_name(id))
    }

    /// Resolve a style rule to node IDs, including proxies and original members.
    pub fn select_nodes<'a>(&'a self, selector: &'a StyleSelector<String>) -> &'a [String] {
        selector.resolve(&self.prepared.request.style.nodes)
    }

    /// Resolve a style rule to group IDs before mapping them to visible frames.
    pub fn select_groups<'a>(&'a self, selector: &'a StyleSelector<String>) -> &'a [String] {
        selector.resolve(&self.prepared.request.style.groups)
    }

    /// Resolve a style rule to original edge indices in input order.
    pub fn select_edges<'a>(&'a self, selector: &'a StyleSelector<EdgeId>) -> &'a [EdgeId] {
        selector.resolve(&self.prepared.request.style.edges)
    }

    /// Resolve an input edge to its visible path, including merged edges.
    pub fn visible_edge(&self, original: EdgeId) -> Option<EdgeId> {
        match self.view() {
            None => self.prepared.request.edges.get(original).map(|_| original),
            Some(view) => match view.origins.edge_map.get(original)? {
                EdgeTarget::Visible(id) => Some(*id),
                EdgeTarget::Internal(_) => None,
            },
        }
    }

    /// Merged paths display the first original edge's caption.
    pub fn edge_layout(&self, id: EdgeId) -> Option<&TextLayout> {
        let original = match self.view() {
            None => id,
            Some(view) => *view.origins.edges[id].first()?,
        };
        self.prepared.request.edges[original]
            .label
            .as_ref()?
            .layout
            .as_deref()
    }

    /// Visible proxies with a measured member grid.
    pub fn member_proxies(&self) -> Vec<NodeId> {
        self.geometry()
            .nodes
            .iter()
            .filter_map(|node| self.member_layout(node.id).map(|_| node.id))
            .collect()
    }

    /// Local rectangles and lines in the same order as the projected node's origins.
    pub fn member_layout(&self, id: NodeId) -> Option<(&LayoutResult, &[TextLayout])> {
        let members = self.proxy(id)?.members.as_ref()?;
        Some((&members.layout, &members.text))
    }

    /// Image defaults with the same spacing and icon metrics used for measurement.
    #[cfg(feature = "render")]
    pub fn render_config(&self) -> crate::render::RenderConfig {
        let cfg = &self.prepared.request.style.config;
        crate::render::RenderConfig {
            icon_size: cfg.icon_size,
            icon_gap: cfg.icon_gap,
            member_grid: cfg.member_grid.clone(),
            member_header_ratio: cfg.member_header_ratio,
            member_header_max: cfg.member_header_max,
            member_width_ratio: cfg.member_width_ratio,
            member_height_ratio: cfg.member_height_ratio,
            ..Default::default()
        }
    }

    /// Display text for a visible node, including a collapsed group.
    pub fn node_text(&self, id: NodeId) -> &str {
        if let Some(proxy) = self.proxy(id) {
            return &proxy.text;
        }
        let request = &self.prepared.request;
        let name = self.node_name(id);
        let Some(view) = self.view() else {
            return request.nodes[id].text.as_deref().unwrap_or(name);
        };
        // A collapsed group keeps its ID even when its descendants were
        // declared first. Its text comes from the group, not a hidden member.
        let origins = &view.origins;
        if !origins.collapsed_groups[id].is_empty() {
            return self
                .prepared
                .graph
                .group_id(name)
                .and_then(|i| request.groups[i].text.as_deref())
                .unwrap_or(name);
        }
        // Aggregates and generated set markers have their own IDs.
        match origins.nodes[id].as_slice() {
            &[i] if request.nodes[i].id == name => request.nodes[i].text.as_deref().unwrap_or(name),
            _ => name,
        }
    }

    fn group(&self, id: GroupId) -> &super::Group {
        let original = self.view().map_or(id, |view| view.origins.groups[id]);
        &self.prepared.request.groups[original]
    }

    /// The heading measured before laying out the visible group's contents.
    pub fn group_layout(&self, id: GroupId) -> Option<&TextLayout> {
        self.group(id).layout.as_deref()
    }

    /// Display text for a visible group, defaulting to its original ID.
    pub fn group_text(&self, id: GroupId) -> &str {
        let group = self.group(id);
        group.text.as_deref().unwrap_or(&group.id)
    }

    /// Include the jumps array whenever the resolved layout options enable it.
    pub fn to_json(&self) -> Result<Vec<u8>, String> {
        super::output::encode_drawing(self, &self.prepared.options)
    }
}
