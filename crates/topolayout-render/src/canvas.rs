//! Compose independent layouts in one SVG document with shared arrowheads.
use crate::{Label, RenderConfig, style::paint};
use std::{collections::BTreeSet, fmt, fs, io, path::Path};

/// A single SVG drawing surface. Coordinates start at its upper left corner.
/// Use [crate::Svg::draw_into] to place a layout without adding a page or margins.
pub struct Canvas {
    width: f64,
    height: f64,
    pub config: RenderConfig,
    pub(crate) markers: BTreeSet<String>,
    pub(crate) body: String,
}

impl Canvas {
    pub fn new(width: f64, height: f64) -> Self {
        Self {
            width,
            height,
            config: RenderConfig::default(),
            markers: BTreeSet::new(),
            body: String::new(),
        }
    }

    /// Set the shared canvas color before placing the first drawing.
    pub fn background(&mut self, color: &str) -> &mut Self {
        if let Some(color) = paint(color) {
            self.config.background = color;
        }
        self
    }

    /// Save as SVG or PNG according to the file extension.
    pub fn save_as(&self, path: impl AsRef<Path>) -> io::Result<()> {
        crate::export::save_as(path.as_ref(), || Ok(self.to_string()))
    }

    #[deprecated(note = "Use save_as() with a .svg path. save_svg() will be removed in 0.2.0.")]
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
        let fill = &self.config.background;
        let font = Label(&self.config.font_family)
            .to_string()
            .replace('"', "&quot;");
        let ink = &self.config.node_color;
        writeln!(
            f,
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" font-family="{font}" fill="{ink}">
<title>Graph layout</title>
<rect width="100%" height="100%" fill="{fill}"/>
{}</svg>"##,
            self.body
        )
    }
}
