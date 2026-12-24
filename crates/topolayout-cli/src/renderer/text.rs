//! Measure and wrap C4 text once for both layout and SVG output.
use super::Label;
use std::fmt::{self, Write};
use topolayout::{EdgeLabel, Size, character_advance, text_width};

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

impl Block {
    // C4 captions can mix font sizes. Submit their wrapped lines and exact box.
    pub fn caption(&self) -> EdgeLabel {
        EdgeLabel {
            text: self.lines.iter().map(|l| l.text.clone()).collect(),
            size: self.padded(6., 4.),
        }
    }

    pub fn padded(&self, x: f64, y: f64) -> Size {
        Size {
            width: (self.width + 2. * x).ceil(),
            height: self.height + 2. * y,
        }
    }

    pub fn add(&mut self, text: &str, size: f64, bold: bool, color: &'static str, max: f64) {
        if !self.lines.is_empty() && !text.is_empty() {
            self.height += 3.;
        }
        let em = if bold { size * 1.06 } else { size };
        for paragraph in text.lines() {
            let mut lines = wrap(paragraph, max / em);
            if lines.len() > 1 {
                // Balance line lengths so the last line rarely has a lone character.
                let mean = text_width(paragraph, 1.) / lines.len() as f64;
                let balanced = wrap(paragraph, (mean + 1.).min(max / em));
                if balanced.len() == lines.len() {
                    lines = balanced;
                }
            }
            for line in lines {
                self.push(line, size, bold, color, em);
            }
        }
    }

    fn push(&mut self, text: &str, size: f64, bold: bool, color: &'static str, em: f64) {
        let text = text.trim();
        self.width = self.width.max(text_width(text, em));
        self.lines.push(Line {
            text: text.into(),
            size,
            bold,
            color,
            baseline: self.height + size + 1.,
        });
        self.height += size + 5.;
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
