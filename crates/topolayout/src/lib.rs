//! Deterministic layered layouts for directed multigraphs.
//!
//! The default build and SVG renderer use only the standard library.
//! Enable `render` for SVG, `png` for SVG and PNG, or `json` for JSON v1.
//! Install the command with `cargo install topolayout --features cli`.
//!
//! Use [Graph::add_default_node] for a 96 × 40 rectangle or [Graph::add_node]
//! for measured dimensions. Use the returned insertion indices to associate
//! application data with the geometry.
//!
//! ```
//! use topolayout::{Graph, LayoutError};
//! let mut graph = Graph::new();
//! let a = graph.add_node("A", 80., 32.)?;
//! graph.add_node("B", 64., 24.)?;
//! let link = graph.add_edge("A", "B")?;
//! let drawing = graph.layout()?;
//! assert_eq!(drawing.edges[link].points[0].y, drawing.nodes[a].bounds.bottom());
//! # Ok::<(), LayoutError>(())
//! ```
#![forbid(unsafe_code)]

mod compound;
mod contracts;
mod geometry;
mod graph;
mod layout;
mod routing;
mod view;

/// Graphs, layout algorithms and geometry, also available at the crate root.
pub mod core {
    pub use crate::contracts::*;
    pub use crate::geometry::{Point, Rect, Size};
}
pub use core::*;

#[cfg(feature = "json")]
pub mod json;

#[cfg(feature = "render")]
pub mod render;
