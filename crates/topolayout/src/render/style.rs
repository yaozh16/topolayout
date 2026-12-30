//! Drawing properties keyed by visible geometry IDs, independent of the layout engine.
mod config;
use crate::render::{Icon, NodeShape};
use crate::{EdgeId, GroupId, NodeId, Point, Rect, TextLayout, text_width};
pub use config::RenderConfig;
use std::collections::HashMap;

/// Placement of a built-in icon relative to the node label.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconPosition {
    #[default]
    Left,
    Right,
    Top,
    Bottom,
}

impl IconPosition {
    pub(crate) fn horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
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

/// Which ends of a path carry arrowheads.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrowheads {
    None,
    #[default]
    End,
    Both,
}

/// A partial style. Each setter replaces just that property.
#[derive(Default, Debug, Clone)]
pub struct Style {
    pub(crate) text: Option<Box<TextLayout>>,
    // Diagram styles are chained after adding the text. Resolve the final icon
    // at layout time and share its wrapped lines with the SVG drawing.
    pub(crate) measured: Option<Box<std::sync::OnceLock<TextLayout>>>,
    pub(crate) icon: Option<Icon>,
    pub(crate) position: IconPosition,
    pub(crate) fill: Option<String>,
    pub(crate) stroke: Option<String>,
    pub(crate) stroke_width: Option<f64>,
    pub(crate) dashed: bool,
    pub(crate) shape: NodeShape,
    pub(crate) arrows: Arrowheads,
    pub(crate) color: Option<String>,
}

/// Accept only literal RGB colors, never a paint server or an external resource.
pub fn paint(value: &str) -> Option<String> {
    let digits = value.strip_prefix('#')?;
    (matches!(digits.len(), 3 | 6) && digits.bytes().all(|c| c.is_ascii_hexdigit()))
        .then(|| value.to_owned())
}

impl Style {
    /// Supply the lines already measured for this rectangle. This never resizes it.
    pub fn text_layout(&mut self, layout: TextLayout) -> &mut Self {
        self.measured = None;
        self.text = Some(Box::new(layout));
        self
    }

    pub(crate) fn node_text(&self) -> Option<&TextLayout> {
        self.measured
            .as_ref()
            .and_then(|m| m.get())
            .or(self.text.as_deref())
    }

    pub(crate) fn reset_measurement(&mut self) {
        if let Some(measured) = &mut self.measured {
            measured.take();
        }
    }

    /// Draw this outline inside the node bounds.
    pub fn shape(&mut self, shape: NodeShape) -> &mut Self {
        self.shape = shape;
        self
    }

    /// Set the arrowheads on an edge without reversing its layout direction.
    pub fn arrows(&mut self, arrows: Arrowheads) -> &mut Self {
        self.arrows = arrows;
        self
    }

    /// Set the built-in symbol next to a node label.
    pub fn icon(&mut self, icon: Icon) -> &mut Self {
        self.reset_measurement();
        self.icon = Some(icon);
        self
    }

    /// Position the icon inside the existing node rectangle.
    pub fn icon_position(&mut self, position: IconPosition) -> &mut Self {
        self.reset_measurement();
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

    /// Draw the edge with a dashed stroke, keeping its arrowhead solid.
    pub fn dashed(&mut self, dashed: bool) -> &mut Self {
        self.dashed = dashed;
        self
    }
}

/// Membership captions use drawing units for spacing and ems for vertical metrics.
#[derive(Debug, Clone, Copy)]
pub struct MembershipLabelConfig {
    pub font_size: f64,
    /// Space between the frame sides and the padded caption.
    pub margin_x: f64,
    /// Space between the bottom of the caption and the top of the frame.
    pub gap: f64,
    pub padding_x: f64,
    pub ascent_em: f64,
    pub descent_em: f64,
    /// Width adjustment for the bold label.
    pub width_factor: f64,
}

impl Default for MembershipLabelConfig {
    fn default() -> Self {
        let font_size = 11.;
        Self {
            font_size,
            margin_x: 6.,
            gap: 1.,
            padding_x: 2.,
            ascent_em: 10. / font_size,
            descent_em: 4. / font_size,
            width_factor: 12. / font_size,
        }
    }
}

impl MembershipLabelConfig {
    // Derive the text baseline and collision box from the same font metrics.
    pub(crate) fn placement(self, name: &str, frame: Rect) -> (Point, Rect) {
        let ascent = self.font_size * self.ascent_em;
        let descent = self.font_size * self.descent_em;
        let baseline = Point {
            x: frame.x + self.margin_x + self.padding_x,
            y: frame.y - self.gap - descent,
        };
        let bounds = Rect {
            x: frame.x + self.margin_x,
            y: baseline.y - ascent,
            width: text_width(name, self.font_size * self.width_factor) + 2. * self.padding_x,
            height: ascent + descent,
        };
        (baseline, bounds)
    }
}

/// Style a precomputed layout by its visible indices.
#[derive(Default)]
pub struct Styles {
    pub membership_label: MembershipLabelConfig,
    pub render: RenderConfig,
    pub(crate) nodes: HashMap<NodeId, Style>,
    pub(crate) groups: HashMap<GroupId, Style>,
    pub(crate) edges: HashMap<EdgeId, Style>,
}

impl Styles {
    /// Set the page color for standalone drawings and line jump halos.
    pub fn background(&mut self, color: &str) -> &mut Self {
        if let Some(color) = paint(color) {
            self.render.background = color;
        }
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
