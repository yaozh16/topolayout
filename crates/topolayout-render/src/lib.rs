//! Draw an SVG with the Rust SDK. No JSON adapter or external renderer is needed.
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

mod canvas;
mod icons;
mod style;
mod svg;
mod view;

pub use canvas::Canvas;
pub use icons::Icon;
pub use style::{IconPosition, Style, Styles};
pub use svg::{Label, Svg, labels};
pub use topolayout::{Axis, Direction, LayoutError, LayoutOptions, Size, ViewSpec};
pub use view::DiagramView;

use std::{fs, io, path::Path};
use topolayout::{EdgeLabel, Graph, LayoutResult, text_width};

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
        let width = (text_width(&name, 16.) + 56.).ceil().max(96.);
        self.add_node(name, width, 44.)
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
        let id = self.graph.add_node(name, width, height)?;
        self.nodes.push(text.into());
        Ok(self.styles.node(id))
    }

    pub fn add_group(&mut self, name: impl Into<String>) -> Result<&mut Style, LayoutError> {
        let name = name.into();
        let id = self.graph.add_group(&name)?;
        self.groups.push(name);
        Ok(self.styles.group(id))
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

    /// Complete layout before opening the output file.
    pub fn save_svg(&self, path: impl AsRef<Path>) -> io::Result<()> {
        fs::write(path, self.svg().map_err(io::Error::other)?)
    }
}
