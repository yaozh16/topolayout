//! Deterministic layered layouts for directed multigraphs.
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

pub use contracts::*;
pub use geometry::{Point, Rect, Size};
