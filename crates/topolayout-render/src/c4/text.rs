//! Measure and wrap C4 text once for both layout and SVG output.
use super::{Config, Label};
use std::fmt::{self, Write};
use topolayout::{Dimension, EdgeLabel, LayoutError, Size, TextConfig, TextLayout};

#[derive(Default)]
pub(super) struct Block {
    lines: Vec<Line>,
    pub width: f64,
    pub height: f64,
}

struct Line {
    text: String,
    size: f64,
    bold: bool,
    color: &'static str,
    baseline: f64,
}

impl Block {
    // C4 captions can mix font sizes. Submit their wrapped lines and exact box.
    pub fn caption(&self) -> EdgeLabel {
        let config = TextConfig::edge_label();
        EdgeLabel {
            text: self.lines.iter().map(|l| l.text.clone()).collect(),
            size: self.padded(config.padding_x, config.padding_y),
        }
    }

    pub fn padded(&self, x: f64, y: f64) -> Size {
        Size {
            width: (self.width + 2. * x).ceil(),
            height: self.height + 2. * y,
        }
    }

    pub fn add(
        &mut self,
        cfg: &Config,
        text: &str,
        size: f64,
        bold: bool,
        color: &'static str,
        max: f64,
    ) -> Result<(), LayoutError> {
        if text.is_empty() {
            return Ok(());
        }
        if !self.lines.is_empty() {
            self.height += cfg.paragraph_gap;
        }
        let config = TextConfig {
            width: Dimension::Fixed(max),
            height: Dimension::Auto,
            font_size: if bold { size * cfg.bold_factor } else { size },
            line_height: size + cfg.line_gap,
            padding_x: 0.,
            padding_y: 0.,
            ..TextConfig::node()
        };
        let measured = TextLayout::measure(text, &config)?;
        self.width = self.width.max(measured.content_size.width);
        for text in measured.lines {
            self.lines.push(Line {
                text,
                size,
                bold,
                color,
                baseline: self.height + size + cfg.baseline_offset,
            });
            self.height += config.line_height;
        }
        Ok(())
    }

    pub fn draw(&self, out: &mut String, cx: f64, top: f64) -> fmt::Result {
        for l in &self.lines {
            let weight = if l.bold { "bold" } else { "normal" };
            writeln!(
                out,
                r#"<text x="{cx}" y="{}" font-size="{}" font-weight="{weight}" fill="{}">{}</text>"#,
                top + l.baseline,
                l.size,
                l.color,
                Label(&l.text)
            )?;
        }
        Ok(())
    }
}
