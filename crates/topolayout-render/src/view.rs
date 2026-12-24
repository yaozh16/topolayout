//! Draw a projected graph with optional detail inside its aggregate and collapsed nodes.
use crate::{Diagram, LayoutError, Styles, Svg, ViewSpec};
use std::{collections::HashMap, fs, io, path::Path};
use topolayout::{Algorithm, Graph, LayoutOptions, LayoutResult, NodeId, ViewLayout, text_width};

/// A projection with independent drawing styles keyed by visible IDs.
pub struct DiagramView<'a> {
    source: &'a Diagram,
    layout: ViewLayout,
    show_members: bool,
    member_overrides: HashMap<String, bool>,
    pub styles: Styles,
}

impl Diagram {
    /// Project once. Changing the drawing options never changes the projection.
    pub fn view(&self, spec: &ViewSpec) -> Result<DiagramView<'_>, LayoutError> {
        let layout = self.graph.layout_view(spec, &self.options)?;
        let mut styles = Styles {
            background: self.styles.background.clone(),
            ..Styles::default()
        };
        // Visible indices can differ from insertion indices. Aggregates get
        // their own style and a collapsed group keeps its original colors.
        for (i, name) in layout.node_names.iter().enumerate() {
            if let Some(id) = self.graph.node_id(name) {
                if let Some(style) = self.styles.nodes.get(&id) {
                    styles.nodes.insert(i, style.clone());
                }
            } else if let Some(id) = self.graph.group_id(name)
                && let Some(style) = self.styles.groups.get(&id)
            {
                styles.nodes.insert(i, style.clone());
            }
        }
        for (i, id) in layout.origins.groups.iter().enumerate() {
            if let Some(style) = self.styles.groups.get(id) {
                styles.groups.insert(i, style.clone());
            }
        }
        // A merged route initially uses its first original edge's style.
        for (i, edges) in layout.origins.edges.iter().enumerate() {
            if let Some(style) = edges.first().and_then(|id| self.styles.edges.get(id)) {
                styles.edges.insert(i, style.clone());
            }
        }
        Ok(DiagramView {
            source: self,
            layout,
            styles,
            show_members: false,
            member_overrides: HashMap::new(),
        })
    }
}

impl DiagramView<'_> {
    /// Geometry, visible names and mappings back to original IDs.
    pub fn layout(&self) -> &ViewLayout {
        &self.layout
    }

    /// Set the default for aggregates and collapsed groups without an override.
    /// Off by default. Internal edges stay hidden and outer routes do not move.
    pub fn show_members(&mut self, enabled: bool) -> &mut Self {
        self.show_members = enabled;
        self
    }

    /// Override the default for one visible aggregate or collapsed group by name.
    /// Repeated calls for the same name use the last value.
    pub fn show_members_for(&mut self, name: impl Into<String>, enabled: bool) -> &mut Self {
        self.member_overrides.insert(name.into(), enabled);
        self
    }

    /// Prepare the visible diagram for rendering on a shared canvas.
    pub fn drawing(&self) -> Result<Svg<'_>, LayoutError> {
        let view = &self.layout;
        let mut svg = Svg::new(
            &view.geometry,
            &self.styles,
            |i| {
                let name = &view.node_names[i];
                self.source
                    .graph
                    .node_id(name)
                    .map_or(name.as_str(), |id| self.source.nodes[id].as_str())
            },
            |i| &view.group_names[i],
        );
        svg.regions = &view.regions;
        if self.show_members || !self.member_overrides.is_empty() {
            for (id, name) in view.node_names.iter().enumerate() {
                // A one-member aggregate still has its own proxy name.
                if !self
                    .member_overrides
                    .get(name)
                    .copied()
                    .unwrap_or(self.show_members)
                    || self.source.graph.node_id(name).is_some()
                {
                    continue;
                }
                svg.add_member_grid(view, id, |i| &self.source.nodes[i], &self.source.styles)?;
            }
        }
        Ok(svg)
    }

    pub fn svg(&self) -> Result<String, LayoutError> {
        Ok(self.drawing()?.to_string())
    }

    pub fn save_svg(&self, path: impl AsRef<Path>) -> io::Result<()> {
        fs::write(path, self.svg().map_err(io::Error::other)?)
    }
}

// Reuse the SDK grid and ordinary node renderer. The original graph and
// the visible graph retain their own IDs, dimensions and edge lists.
pub(crate) struct MemberGrid<'a> {
    labels: Vec<&'a str>,
    styles: Styles,
    pub layout: LayoutResult,
}

impl MemberGrid<'_> {
    pub fn drawing(&self) -> Svg<'_> {
        Svg::new(&self.layout, &self.styles, |i| self.labels[i], |_| "")
    }
}

impl<'a> Svg<'a> {
    /// Draw a proxy's original nodes using the projection's origin map.
    /// The label callback and styles use original node IDs, not visible indices.
    pub fn add_member_grid(
        &mut self,
        view: &ViewLayout,
        proxy: NodeId,
        label: impl Fn(NodeId) -> &'a str,
        source: &Styles,
    ) -> Result<(), LayoutError> {
        let ids = view
            .origins
            .nodes
            .get(proxy)
            .ok_or(LayoutError::UnknownNodeId(proxy))?;
        if ids.is_empty() {
            return Ok(());
        }
        let mut graph = Graph::new();
        let mut styles = Styles::default();
        let mut labels = Vec::with_capacity(ids.len());
        let columns = (ids.len() as f64).sqrt().ceil() as usize;
        let options = LayoutOptions::default()
            .algorithm(Algorithm::Grid { columns })
            .node_spacing(4.)
            .rank_spacing(6.);
        for &id in ids {
            let name = label(id);
            let original = source.nodes.get(&id);
            let icon = original.is_some_and(|s| s.icon.is_some());
            let padding = if icon { 44. } else { 16. };
            let width = (text_width(name, 16.) + padding).ceil().max(52.);
            // Display text can repeat even though the original IDs are unique.
            let local = graph.add_node(id.to_string(), width, if icon { 36. } else { 24. })?;
            labels.push(name);
            if let Some(original) = original {
                styles.nodes.insert(local, original.clone());
            }
        }
        let layout = graph.layout_with(&options)?;
        self.members.insert(
            proxy,
            MemberGrid {
                labels,
                styles,
                layout,
            },
        );
        Ok(())
    }
}
