//! Text metrics shared by the layout engine and renderers.
use super::{EdgeId, Graph, LayoutError, Size, TextConfig};

/// A horizontal edge caption. Override either dimension of the measured box
/// when the renderer uses a different font or padding.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeLabel {
    pub text: Vec<String>,
    pub size: Size,
}

impl EdgeLabel {
    pub const FONT_SIZE: f64 = TextConfig::edge_label().font_size;
    pub const LINE_HEIGHT: f64 = TextConfig::edge_label().line_height;

    /// Measure the widest line and the full line stack, including padding.
    pub fn new(lines: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let mut text = Vec::new();
        for line in lines {
            let line = line.into();
            if line.contains('\n') {
                text.extend(
                    line.split('\n')
                        .map(|s| s.trim_end_matches('\r').to_owned()),
                );
            } else {
                text.push(line);
            }
        }
        let size = TextConfig::edge_label().natural_size(&text);
        Self { text, size }
    }
}

/// Estimate a line's width in layout units without loading system fonts.
pub fn text_width(text: &str, em: f64) -> f64 {
    text.chars().map(character_advance).sum::<f64>() * em
}

/// Estimated advance in em units, also used for wrapping styled text.
pub fn character_advance(c: char) -> f64 {
    match c {
        'i' | 'j' | 'l' | ' ' | '.' | ',' | ':' | ';' | '!' | '|' => 0.36,
        'm' | 'w' | 'M' | 'W' | '@' => 0.96,
        'A'..='Z' => 0.76,
        c if c.is_ascii() => 0.62,
        _ => 1.0,
    }
}

impl Graph {
    /// Attach a caption before layout. An empty list removes the caption.
    pub fn set_edge_label(&mut self, id: EdgeId, label: EdgeLabel) -> Result<(), LayoutError> {
        if id >= self.edges.len() {
            return Err(LayoutError::UnknownEdge(id));
        }
        if ![label.size.width, label.size.height]
            .iter()
            .all(|n| n.is_finite() && *n > 0.)
        {
            return Err(LayoutError::InvalidSize);
        }
        if label.text.is_empty() {
            self.labels.remove(&id);
        } else {
            self.labels.insert(id, label);
        }
        Ok(())
    }
}
