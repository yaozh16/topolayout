//! Fit a measured stack into the available rectangle without reflowing it.
use super::Label;
use std::fmt::{self, Write};
use topolayout::TextLayout;

pub(super) struct Fitted<'a> {
    layout: &'a TextLayout,
    pub width: f64,
    pub height: f64,
    scale: f64,
}

impl<'a> Fitted<'a> {
    pub fn new(layout: &'a TextLayout, width: f64, height: f64) -> Self {
        let config = layout.config;
        let content = layout.content_size;
        // If even the padding cannot fit, scale it with the text.
        let fit = |span: f64, padding: f64, extent: f64| {
            let space = span - 2. * padding;
            if space <= 0. {
                span / (2. * padding + extent)
            } else if extent > space {
                space / extent
            } else {
                1.
            }
        };
        let scale = fit(width, config.padding_x, content.width).min(fit(
            height,
            config.padding_y,
            content.height,
        ));
        Self {
            layout,
            width: content.width * scale,
            height: content.height * scale,
            scale,
        }
    }

    pub fn draw(&self, out: &mut String, cx: f64, cy: f64, ink: &str, weight: u16) -> fmt::Result {
        self.draw_at(out, (cx, "middle"), cy, ink, weight)
    }

    pub fn draw_at(
        &self,
        out: &mut String,
        (x, anchor): (f64, &str),
        cy: f64,
        ink: &str,
        weight: u16,
    ) -> fmt::Result {
        let config = self.layout.config;
        let size = config.font_size.min(config.line_height) * self.scale;
        let step = config.line_height * self.scale;
        let mut y = cy + (step - self.height) / 2. + size * config.baseline_em;
        for line in &self.layout.lines {
            writeln!(
                out,
                r#"<text x="{x}" y="{y}" text-anchor="{anchor}" font-size="{size}" font-weight="{weight}" fill="{ink}" xml:space="preserve">{}</text>"#,
                Label(line)
            )?;
            y += step;
        }
        Ok(())
    }
}
