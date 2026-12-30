//! Resolve text into lines and a rectangle before placing the graph.
use super::{LayoutError, Size, character_advance, text_width};

/// Each axis is independent. A fixed width wraps only when height is automatic.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dimension {
    Auto,
    Fixed(f64),
}

/// All distances are in layout units. Padding applies to each side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextConfig {
    pub width: Dimension,
    pub height: Dimension,
    pub font_size: f64,
    pub line_height: f64,
    pub padding_x: f64,
    pub padding_y: f64,
    /// Offset from the center of each line to its alphabetic baseline in ems.
    pub baseline_em: f64,
}

impl Default for TextConfig {
    fn default() -> Self {
        Self::node()
    }
}

impl TextConfig {
    /// A group heading shares the top inset with the boundary routing lanes.
    pub const fn group() -> Self {
        Self {
            width: Dimension::Auto,
            height: Dimension::Auto,
            font_size: 18.,
            line_height: 22.,
            padding_x: 8.,
            padding_y: 1.,
            baseline_em: Self::node().baseline_em,
        }
    }

    pub const fn node() -> Self {
        Self {
            width: Dimension::Auto,
            height: Dimension::Auto,
            font_size: 15.,
            line_height: 20.,
            padding_x: 12.,
            padding_y: 8.,
            baseline_em: 0.34,
        }
    }

    pub const fn edge_label() -> Self {
        Self {
            width: Dimension::Auto,
            height: Dimension::Auto,
            font_size: 14.,
            line_height: 19.,
            padding_x: 2.,
            padding_y: 1.,
            baseline_em: Self::node().baseline_em,
        }
    }

    fn validate(&self) -> Result<(), LayoutError> {
        if !self.baseline_em.is_finite()
            || [self.font_size, self.line_height]
                .iter()
                .any(|v| !v.is_finite() || *v <= 0.)
            || [self.padding_x, self.padding_y]
                .iter()
                .any(|v| !v.is_finite() || *v < 0.)
            || [self.width, self.height]
                .iter()
                .any(|d| matches!(d, Dimension::Fixed(v) if !v.is_finite() || *v <= 0.))
        {
            return Err(LayoutError::InvalidSize);
        }
        Ok(())
    }

    fn content_size(&self, lines: &[String]) -> Size {
        let width = lines
            .iter()
            .map(|s| text_width(s, self.font_size))
            .fold(0., f64::max);
        Size {
            width,
            height: lines.len() as f64 * self.line_height,
        }
    }

    /// Size of a stack of hard lines with no reflow.
    pub fn natural_size(&self, lines: &[String]) -> Size {
        self.padded(self.content_size(lines))
    }

    fn padded(&self, content: Size) -> Size {
        Size {
            width: content.width.ceil() + 2. * self.padding_x,
            height: content.height + 2. * self.padding_y,
        }
    }
}

/// The resolved geometry and display lines, shared by layout and image export.
#[derive(Clone, Debug, PartialEq)]
pub struct TextLayout {
    pub size: Size,
    /// Unscaled line stack, excluding padding.
    pub content_size: Size,
    pub lines: Vec<String>,
    pub config: TextConfig,
    /// True only if wrapping added a line beyond the input's hard breaks.
    pub wrapped: bool,
}

impl TextLayout {
    /// Keep explicit line breaks, including empty and trailing lines.
    pub fn measure(text: &str, config: &TextConfig) -> Result<Self, LayoutError> {
        Self::with_icon(text, config, None)
    }

    pub(crate) fn with_icon(
        text: &str,
        config: &TextConfig,
        icon: Option<(bool, f64, f64)>,
    ) -> Result<Self, LayoutError> {
        config.validate()?;
        let reserved = match icon {
            Some((true, side, gap)) => side + gap,
            _ => 0.,
        };
        let mut lines = Vec::new();
        let mut wrapped = false;
        for line in text.split('\n').map(|s| s.trim_end_matches('\r')) {
            if let (Dimension::Fixed(width), Dimension::Auto) = (config.width, config.height) {
                let limit = (width - reserved - 2. * config.padding_x) / config.font_size;
                let parts = balanced_lines(line, limit);
                if parts.len() > 1 {
                    wrapped = true;
                    lines.extend(parts.into_iter().map(str::to_owned));
                    continue;
                }
            }
            lines.push(line.to_owned());
        }
        let content_size = config.content_size(&lines);
        let content = if let Some((horizontal, side, gap)) = icon {
            let symbol = Size {
                width: side,
                height: side,
            };
            crate::layout::tracks::Tracks::pair(symbol, content_size, horizontal, gap).0
        } else {
            content_size
        };
        let mut size = config.padded(content);
        if let Dimension::Fixed(width) = config.width {
            size.width = width;
        }
        if let Dimension::Fixed(height) = config.height {
            size.height = height;
        }
        if ![size.width, size.height]
            .iter()
            .all(|v| v.is_finite() && *v > 0.)
        {
            return Err(LayoutError::InvalidSize);
        }
        Ok(Self {
            size,
            content_size,
            lines,
            config: *config,
            wrapped,
        })
    }
}

// Balance a short last line without increasing the number of rows.
fn balanced_lines(text: &str, limit: f64) -> Vec<&str> {
    let lines = wrap(text, limit);
    if lines.len() > 1 {
        let mean = text_width(text, 1.) / lines.len() as f64;
        let balanced = wrap(text, (mean + 1.).min(limit));
        if balanced.len() == lines.len() {
            return balanced;
        }
    }
    lines
}

// Keep Latin words together, allow breaks between CJK characters and
// keep closing punctuation on the same line as the preceding word.
fn wrap(mut text: &str, limit: f64) -> Vec<&str> {
    let mut lines = vec![];
    while !text.is_empty() {
        let mut cut = 0;
        let mut used = 0.;
        let mut end = text.len();
        let mut prev = ' ';
        for (i, c) in text.char_indices() {
            if (!prev.is_ascii() || !c.is_ascii() || " /-".contains(prev))
                && !"。，、：；！？）】,.:;)".contains(c)
            {
                cut = i;
            }
            used += character_advance(c);
            if i > 0 && used > limit {
                end = if cut == 0 { i } else { cut };
                break;
            }
            prev = c;
        }
        lines.push(text[..end].trim());
        text = text[end..].trim_start();
    }
    lines
}
