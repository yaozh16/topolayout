//! Draw a projected graph with optional detail inside its aggregate and collapsed nodes.
use crate::layout::content::{ContentConfig, MemberText};
use crate::render::{Diagram, LayoutError, Styles, Svg, ViewSpec};
use crate::{Dimension, Gaps, LayoutResult, NodeId, TextConfig, TextLayout, ViewLayout};
use std::borrow::Cow;
use std::{collections::HashMap, io, path::Path};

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
        let layout = self.measured_graph()?.layout_view(spec, &self.options)?;
        let mut styles = Styles {
            render: self.styles.render.clone(),
            membership_label: self.styles.membership_label,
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
                // Collapsed frames use node typography and their own dimensions.
                let mut proxy = style.clone();
                proxy.text = None;
                styles.nodes.insert(i, proxy);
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

    /// Save as SVG, or as PNG with the `png` feature, according to the file extension.
    pub fn save_as(&self, path: impl AsRef<Path>) -> io::Result<()> {
        crate::render::export::save_as(path.as_ref(), || self.svg())
    }
}

// Reuse the SDK grid and ordinary node renderer. The original graph and
// the visible graph retain their own IDs, dimensions and edge lists.
pub(crate) struct MemberGrid<'a> {
    labels: Vec<&'a str>,
    styles: Styles,
    pub layout: Cow<'a, LayoutResult>,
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
        let cfg = &self.styles.render;
        let mut grid = cfg.member_grid.clone();
        grid.column_gaps
            .get_or_insert(Gaps::Uniform(cfg.member_spacing));
        grid.row_gaps
            .get_or_insert(Gaps::Uniform(cfg.member_rank_spacing));
        let config = ContentConfig {
            icon_size: cfg.icon_size,
            icon_gap: cfg.icon_gap,
            member_grid: grid,
            member_width_ratio: cfg.member_width_ratio,
            ..ContentConfig::default()
        };
        let mut items: Vec<_> = ids
            .iter()
            .map(|&id| {
                let style = source.nodes.get(&id);
                let text = style.and_then(|s| s.text.as_ref());
                let config = TextConfig {
                    width: Dimension::Auto,
                    height: Dimension::Auto,
                    ..text.map_or_else(TextConfig::node, |t| t.config)
                };
                MemberText {
                    text: label(id),
                    config,
                    horizontal_icon: style.and_then(|s| s.icon.map(|_| s.position.horizontal())),
                }
            })
            .collect();
        let members = config.members(&mut items, Dimension::Auto)?;
        self.insert_members(
            proxy,
            ids,
            |i| items[i].text,
            source,
            Cow::Owned(members.layout),
            &members.text,
        );
        Ok(())
    }

    /// Draw the grid measured for a JSON view without sizing or wrapping it again.
    #[cfg(feature = "json")]
    pub fn add_prepared_members(
        &mut self,
        drawing: &'a crate::json::Drawing<'_>,
        proxy: NodeId,
        source: &Styles,
    ) {
        if let (Some(view), Some((layout, text))) = (drawing.view(), drawing.member_layout(proxy)) {
            let ids = &view.origins.nodes[proxy];
            self.insert_members(
                proxy,
                ids,
                |i| drawing.original_node(ids[i]).1,
                source,
                Cow::Borrowed(layout),
                text,
            );
        }
    }

    fn insert_members(
        &mut self,
        proxy: NodeId,
        ids: &[NodeId],
        label: impl Fn(usize) -> &'a str,
        source: &Styles,
        layout: Cow<'a, LayoutResult>,
        text: &[TextLayout],
    ) {
        let mut styles = Styles {
            render: self.styles.render.clone(),
            ..Styles::default()
        };
        let mut labels = Vec::with_capacity(ids.len());
        for (local, &id) in ids.iter().enumerate() {
            let mut style = source.nodes.get(&id).cloned().unwrap_or_default();
            style.text_layout(text[local].clone());
            labels.push(label(local));
            styles.nodes.insert(local, style);
        }
        self.members.insert(
            proxy,
            MemberGrid {
                labels,
                styles,
                layout,
            },
        );
    }
}
