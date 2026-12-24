//! Drawing properties keyed by visible geometry IDs, independent of the layout engine.
use crate::Icon;
use std::collections::HashMap;
use topolayout::{EdgeId, GroupId, NodeId};

/// Placement of a built-in icon relative to the node label.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconPosition {
    #[default]
    Left,
    Right,
    Top,
    Bottom,
}

impl std::str::FromStr for IconPosition {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        match name {
            "left" => Ok(Self::Left),
            "right" => Ok(Self::Right),
            "top" => Ok(Self::Top),
            "bottom" => Ok(Self::Bottom),
            _ => Err(format!("unknown icon position {name:?}")),
        }
    }
}

/// A partial style. Each setter replaces just that property.
#[derive(Default, Debug, Clone)]
pub struct Style {
    pub(crate) icon: Option<Icon>,
    pub(crate) position: IconPosition,
    pub(crate) fill: Option<String>,
    pub(crate) stroke: Option<String>,
    pub(crate) stroke_width: Option<f64>,
    pub(crate) color: Option<String>,
}

// Emit only literal colors, never a paint server or an external resource.
pub(crate) fn paint(value: &str) -> Option<String> {
    let digits = value.strip_prefix('#')?;
    (matches!(digits.len(), 3 | 6) && digits.bytes().all(|c| c.is_ascii_hexdigit()))
        .then(|| value.to_owned())
}

impl Style {
    /// Set the built-in symbol next to a node label.
    pub fn icon(&mut self, icon: Icon) -> &mut Self {
        self.icon = Some(icon);
        self
    }

    /// Position the icon inside the existing node rectangle.
    pub fn icon_position(&mut self, position: IconPosition) -> &mut Self {
        self.position = position;
        self
    }

    /// Set the solid fill of a node, group or edge caption using #RGB or #RRGGBB.
    pub fn fill(&mut self, color: &str) -> &mut Self {
        self.fill = paint(color);
        self
    }

    /// Set the outline or edge color, including the arrowhead.
    pub fn stroke(&mut self, color: &str) -> &mut Self {
        self.stroke = paint(color);
        self
    }

    /// Set the text color for a node, group or edge caption.
    pub fn color(&mut self, color: &str) -> &mut Self {
        self.color = paint(color);
        self
    }

    pub fn stroke_width(&mut self, width: f64) -> &mut Self {
        self.stroke_width = (width.is_finite() && width >= 0.).then_some(width);
        self
    }
}

/// Style a precomputed layout by its visible indices.
#[derive(Default)]
pub struct Styles {
    pub(crate) background: Option<String>,
    pub(crate) nodes: HashMap<NodeId, Style>,
    pub(crate) groups: HashMap<GroupId, Style>,
    pub(crate) edges: HashMap<EdgeId, Style>,
}

impl Styles {
    /// Set the page color for standalone drawings and line jump halos.
    pub fn background(&mut self, color: &str) -> &mut Self {
        self.background = paint(color);
        self
    }

    pub fn node(&mut self, id: NodeId) -> &mut Style {
        self.nodes.entry(id).or_default()
    }
    pub fn group(&mut self, id: GroupId) -> &mut Style {
        self.groups.entry(id).or_default()
    }
    pub fn edge(&mut self, id: EdgeId) -> &mut Style {
        self.edges.entry(id).or_default()
    }
}
