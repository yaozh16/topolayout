//! Prepare a JSON graph once and keep output encoding separate from layout.
use super::{
    Collapse, Graph, GroupId, LayoutError, LayoutOptions, LayoutResult, LineJump, NodeId, Request,
    ViewLayout, ViewSpec,
};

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
    Graph(LayoutResult),
    View(Box<ViewLayout>),
}

impl PreparedRequest {
    /// Build the SDK graph and resolve the names in a JSON v1 request.
    pub fn parse(input: &[u8]) -> Result<Self, String> {
        let request: Request = serde_json::from_slice(input).map_err(|e| e.to_string())?;
        if request.version.unwrap_or(1) != 1 {
            return Err("unsupported schema version".into());
        }
        let mut graph = request.build().map_err(|e| e.to_string())?;
        let options = request.options.build()?;
        let view = if let Some(view) = &request.view {
            let mut spec = view.build(&mut graph).map_err(|e| e.to_string())?;
            for (i, e) in request.edges.iter().enumerate() {
                if let Some(class) = &e.class {
                    spec.set_edge_class(i, class);
                }
            }
            Some(spec)
        } else {
            None
        };
        Ok(Self {
            request,
            graph,
            options,
            view,
        })
    }

    /// Solve the graph without rebuilding it or serializing intermediate results.
    pub fn layout(&self) -> Result<Drawing<'_>, LayoutError> {
        let result = match &self.view {
            Some(view) => Geometry::View(Box::new(self.graph.layout_view(view, &self.options)?)),
            None => Geometry::Graph(self.graph.layout_with(&self.options)?),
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

    /// Visible replacement nodes that request member detail in image exports.
    /// Match by ID so a hidden child cannot turn on detail in a collapsed ancestor.
    pub fn member_proxies(&self) -> Vec<NodeId> {
        let (Some(spec), Some(view)) = (&self.prepared.request.view, self.view()) else {
            return Vec::new();
        };
        let mut enabled = std::collections::HashSet::new();
        for item in &spec.aggregates {
            if item.show_members.unwrap_or(false) {
                enabled.insert(item.id.as_str());
            }
        }
        for item in &spec.collapsed_groups {
            match item {
                Collapse::Object(group) if group.show_members.unwrap_or(false) => {
                    enabled.insert(group.id.as_str());
                }
                Collapse::Object(group) => {
                    enabled.remove(group.id.as_str());
                }
                Collapse::Name(name) => {
                    enabled.remove(name.as_str());
                }
            }
        }
        if enabled.is_empty() {
            return Vec::new();
        }
        view.node_names
            .iter()
            .enumerate()
            .filter_map(|(id, name)| enabled.contains(name.as_str()).then_some(id))
            .collect()
    }

    /// Display text for a visible node, including a collapsed group.
    pub fn node_text(&self, id: NodeId) -> &str {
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

    /// Display text for a visible group, defaulting to its original ID.
    pub fn group_text(&self, id: GroupId) -> &str {
        let original = self.view().map_or(id, |view| view.origins.groups[id]);
        let group = &self.prepared.request.groups[original];
        group.text.as_deref().unwrap_or(&group.id)
    }

    /// Include the jumps array whenever the resolved layout options enable it.
    pub fn to_json(&self) -> Result<Vec<u8>, String> {
        let include_jumps = self.prepared.options.line_jump != LineJump::None;
        serde_json::to_vec(&self.output(include_jumps)).map_err(|e| e.to_string())
    }
}
