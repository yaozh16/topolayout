//! Save a rendered SVG directly or rasterize it for PNG output.
use crate::LayoutError;
use std::{fs, io, path::Path};

pub(crate) fn save_as(
    path: &Path,
    draw: impl FnOnce() -> Result<String, LayoutError>,
) -> io::Result<()> {
    // Select the format before layout and finish encoding before opening the file.
    let svg = || draw().map_err(io::Error::other);
    match path.extension() {
        Some(ext) if ext.eq_ignore_ascii_case("svg") => fs::write(path, svg()?),
        #[cfg(feature = "png")]
        Some(ext) if ext.eq_ignore_ascii_case("png") => {
            fs::write(path, svg_to_png(svg()?.as_bytes())?)
        }
        #[cfg(not(feature = "png"))]
        Some(ext) if ext.eq_ignore_ascii_case("png") => Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "enable the `png` feature to save PNG images",
        )),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected a .svg or .png output path",
        )),
    }
}

/// Rasterize a complete SVG with system fonts, preserving its aspect ratio.
#[cfg(feature = "png")]
pub fn svg_to_png(svg: &[u8]) -> io::Result<Vec<u8>> {
    use resvg::{tiny_skia, usvg};
    const MAX_PNG_SIDE: f32 = 8192.0;

    let fonts = usvg::FontdbResolver::system();
    let resolvers = usvg::Resolvers {
        font: &fonts,
        ..Default::default()
    };
    let tree = usvg::Tree::from_data(svg, &usvg::Options::default(), &resolvers)
        .map_err(io::Error::other)?;

    // Fit large diagrams into a bounded raster without changing their aspect ratio.
    let size = tree.size();
    let scale = (MAX_PNG_SIDE / size.width().max(size.height())).min(1.0);
    let mut pixmap = tiny_skia::Pixmap::new(
        (size.width() * scale).ceil() as u32,
        (size.height() * scale).ceil() as u32,
    )
    .ok_or_else(|| io::Error::other("cannot allocate the PNG canvas"))?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    pixmap.encode_png().map_err(io::Error::other)
}
