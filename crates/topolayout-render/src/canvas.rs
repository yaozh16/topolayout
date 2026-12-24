//! Compose independent layouts in one SVG document with shared arrowheads.
use crate::style::paint;
use std::{collections::BTreeSet, fmt, fs, io, path::Path};

/// A single SVG drawing surface. Coordinates start at its upper left corner.
/// Use [crate::Svg::draw_into] to place a layout without adding a page or margins.
pub struct Canvas {
    width: f64,
    height: f64,
    pub(crate) background: Option<String>,
    pub(crate) markers: BTreeSet<String>,
    pub(crate) body: String,
}

impl Canvas {
    pub fn new(width: f64, height: f64) -> Self {
        Self {
            width,
            height,
            background: None,
            markers: BTreeSet::new(),
            body: String::new(),
        }
    }

    /// Set the shared canvas color before placing the first drawing.
    pub fn background(&mut self, color: &str) -> &mut Self {
        self.background = paint(color);
        self
    }

    pub fn save_svg(&self, path: impl AsRef<Path>) -> io::Result<()> {
        fs::write(path, self.to_string())
    }
}

// Applications can add their own SVG annotations between layers.
impl fmt::Write for Canvas {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.body.push_str(text);
        Ok(())
    }
}

impl fmt::Display for Canvas {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (w, h) = (self.width, self.height);
        let fill = self.background.as_deref().unwrap_or("white");
        writeln!(
            f,
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" font-family="DejaVu Sans, Arial, sans-serif" fill="#14334b">
<title>Graph layout</title>
<defs><marker id="arrow" markerWidth="8" markerHeight="8" refX="8" refY="4" markerUnits="userSpaceOnUse" orient="auto"><path d="M0 0L8 4L0 8Z" fill="#325877"/></marker></defs>
<rect width="100%" height="100%" fill="{fill}"/>
{}</svg>"##,
            self.body
        )
    }
}
