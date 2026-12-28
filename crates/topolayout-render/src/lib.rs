//! Draw SVG and PNG diagrams with the Rust SDK.
//!
//! ```
//! use topolayout_render::{Diagram, Icon};
//!
//! let mut graph = Diagram::new();
//! graph.add_node("CPU 0", 132., 48.)?.icon(Icon::Cpu);
//! graph.node("GPU 0")?.icon(Icon::Gpu).fill("#5be5d0");
//! graph.add_edge("CPU 0", "GPU 0")?.stroke("#3866b1");
//! let svg = graph.svg()?;
//! # Ok::<(), topolayout::LayoutError>(())
//! ```
#![forbid(unsafe_code)]

pub mod c4;
mod canvas;
mod export;
mod icons;
mod style;
mod svg;
mod view;

pub use canvas::Canvas;
pub use export::svg_to_png;
pub use icons::Icon;
pub use style::{IconPosition, MembershipLabelConfig, RenderConfig, Style, Styles, paint};
pub use svg::{Label, Svg, labels};
pub use topolayout::{
    Axis, Dimension, Direction, LayoutError, LayoutOptions, Size, TextConfig, TextLayout, ViewSpec,
};
pub use view::DiagramView;

use std::{fs, io, path::Path};
use topolayout::{EdgeLabel, Graph, LayoutResult};

/// A graph with drawing styles attached to its insertion IDs.
#[derive(Default)]
pub struct Diagram {
    graph: Graph,
    nodes: Vec<String>,
    groups: Vec<String>,
    styles: Styles,
    pub options: LayoutOptions,
}

impl Diagram {
    pub fn new() -> Self {
        Self::default()
    }

    /// Change drawing defaults before adding nodes or exporting the diagram.
    pub fn render_config(&mut self) -> &mut RenderConfig {
        &mut self.styles.render
    }

    /// Set the background of a standalone SVG, including line jump halos.
    pub fn background(&mut self, color: &str) -> &mut Self {
        self.styles.background(color);
        self
    }

    /// Access the original graph without invalidating drawing IDs.
    pub fn as_graph(&self) -> &Graph {
        &self.graph
    }

    /// Estimate the size from the label and reserve room for an optional icon.
    pub fn node(&mut self, name: impl Into<String>) -> Result<&mut Style, LayoutError> {
        let name = name.into();
        let text = TextLayout::measure(&name, &TextConfig::node())?;
        let cfg = &self.styles.render;
        let width =
            (text.size.width + cfg.icon_size + cfg.icon_gap).max(Graph::DEFAULT_NODE_SIZE.width);
        let height = text
            .size
            .height
            .max(cfg.icon_size + 2. * text.config.padding_y);
        let id = self.graph.add_node(&name, width, height)?;
        self.nodes.push(name);
        Ok(self.styles.node(id).text_layout(text))
    }

    /// Measure a node before layout and retain the same lines for image export.
    pub fn add_text_node(
        &mut self,
        name: impl Into<String>,
        text: impl Into<String>,
        config: &TextConfig,
    ) -> Result<&mut Style, LayoutError> {
        let text = text.into();
        let layout = TextLayout::measure(&text, config)?;
        let size = layout.size;
        let id = self.graph.add_node(name, size.width, size.height)?;
        self.nodes.push(text);
        Ok(self.styles.node(id).text_layout(layout))
    }

    /// Add a fixed-size node. Its icon and text share the supplied rectangle.
    pub fn add_node(
        &mut self,
        name: impl Into<String>,
        width: f64,
        height: f64,
    ) -> Result<&mut Style, LayoutError> {
        let name = name.into();
        self.add_labeled_node(name.clone(), width, height, name)
    }

    /// Give a fixed-size node a unique ID and a display label that can repeat.
    pub fn add_labeled_node(
        &mut self,
        name: impl Into<String>,
        width: f64,
        height: f64,
        text: impl Into<String>,
    ) -> Result<&mut Style, LayoutError> {
        let text = text.into();
        if text.contains('\n') {
            let config = TextConfig {
                width: Dimension::Fixed(width),
                height: Dimension::Fixed(height),
                ..TextConfig::node()
            };
            return self.add_text_node(name, text, &config);
        }
        let id = self.graph.add_node(name, width, height)?;
        self.nodes.push(text);
        Ok(self.styles.node(id))
    }

    pub fn add_group(&mut self, name: impl Into<String>) -> Result<&mut Style, LayoutError> {
        self.add_text_group(name, &TextConfig::group())
    }

    /// Measure the heading once for the group frame and image export.
    pub fn add_text_group(
        &mut self,
        name: impl Into<String>,
        config: &TextConfig,
    ) -> Result<&mut Style, LayoutError> {
        let name = name.into();
        let title = TextLayout::measure(&name, config)?;
        let id = self.graph.add_group_with_title(&name, &title)?;
        self.groups.push(name);
        Ok(self.styles.group(id).text_layout(title))
    }

    pub fn set_parent(&mut self, child: &str, parent: &str) -> Result<(), LayoutError> {
        self.graph.set_parent(child, parent)
    }

    /// Match the centers of sibling items along one axis.
    pub fn align(&mut self, axis: Axis, names: &[&str]) -> Result<(), LayoutError> {
        self.graph.align(axis, names)
    }

    /// Place sibling items in increasing order along one axis.
    pub fn order(&mut self, axis: Axis, names: &[&str]) -> Result<(), LayoutError> {
        self.graph.order(axis, names)
    }

    /// Give sibling groups the same measured width and height.
    pub fn equal_group_size(&mut self, names: &[&str]) -> Result<(), LayoutError> {
        self.graph.equal_group_size(names)
    }

    /// Each call creates an independent route, even between the same endpoints.
    pub fn add_edge(&mut self, source: &str, target: &str) -> Result<&mut Style, LayoutError> {
        let id = self.graph.add_edge(source, target)?;
        Ok(self.styles.edge(id))
    }

    /// Let the layout engine measure and place the caption before drawing the edge.
    pub fn add_labeled_edge(
        &mut self,
        source: &str,
        target: &str,
        text: impl Into<String>,
    ) -> Result<&mut Style, LayoutError> {
        let id = self.graph.add_edge(source, target)?;
        self.graph.set_edge_label(id, EdgeLabel::new([text]))?;
        Ok(self.styles.edge(id))
    }

    /// Reserve a caption with independently configurable width and height.
    pub fn add_text_edge(
        &mut self,
        source: &str,
        target: &str,
        text: impl Into<String>,
        config: &TextConfig,
    ) -> Result<&mut Style, LayoutError> {
        let text = text.into();
        let layout = TextLayout::measure(&text, config)?;
        let mut label = EdgeLabel::new([text]);
        label.size = layout.size;
        let id = self.graph.add_edge(source, target)?;
        self.graph.set_edge_label(id, label)?;
        Ok(self.styles.edge(id).text_layout(layout))
    }

    /// Obtain the geometry alone without producing an image.
    pub fn layout(&self) -> Result<LayoutResult, LayoutError> {
        self.graph.layout_with(&self.options)
    }

    /// Apply this diagram's styles to a layout returned by [Self::layout].
    pub fn drawing<'a>(&'a self, layout: &'a LayoutResult) -> Svg<'a> {
        Svg::new(
            layout,
            &self.styles,
            |i| &self.nodes[i],
            |i| &self.groups[i],
        )
    }

    /// Draw a self-contained SVG document in memory.
    pub fn svg(&self) -> Result<String, LayoutError> {
        Ok(self.drawing(&self.layout()?).to_string())
    }

    /// Save as SVG or PNG according to the file extension.
    pub fn save_as(&self, path: impl AsRef<Path>) -> io::Result<()> {
        crate::export::save_as(path.as_ref(), || self.svg())
    }

    /// Complete layout before opening the output file.
    #[deprecated(note = "Use save_as() with a .svg path. save_svg() will be removed in 0.2.0.")]
    pub fn save_svg(&self, path: impl AsRef<Path>) -> io::Result<()> {
        fs::write(path, self.svg().map_err(io::Error::other)?)
    }
}
