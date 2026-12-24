//! Render visible graph geometry as standalone SVG or rasterize the same SVG to PNG.
pub(super) mod c4;
mod icons;
mod text;
use resvg::{tiny_skia, usvg};
use serde::Deserialize;
use std::collections::HashMap;
use topolayout::{EdgeTarget, NodeId, Rect};
use topolayout_json::Drawing;
use topolayout_render::{Icon, IconPosition, Label, Style, Styles, Svg, labels};

const MAX_PNG_SIDE: f32 = 8192.0;

pub(super) fn png(svg: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let fonts = usvg::FontdbResolver::system();
    let resolvers = usvg::Resolvers {
        font: &fonts,
        ..Default::default()
    };
    let tree = usvg::Tree::from_data(svg, &usvg::Options::default(), &resolvers)?;

    // Fit large diagrams into a bounded raster without changing their aspect ratio.
    let size = tree.size();
    let scale = (MAX_PNG_SIDE / size.width().max(size.height())).min(1.0);
    let mut pixmap = tiny_skia::Pixmap::new(
        (size.width() * scale).ceil() as u32,
        (size.height() * scale).ceil() as u32,
    )
    .ok_or("cannot allocate the PNG canvas")?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    Ok(pixmap.encode_png()?)
}

// The geometry adapter ignores style. Decode just this field for image exports.
#[derive(Deserialize)]
struct Presentation {
    style: Option<Vec<Rule>>,
}

fn parse_name<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: std::str::FromStr<Err = String>,
{
    Option::<String>::deserialize(deserializer)?
        .as_deref()
        .map(str::parse)
        .transpose()
        .map_err(serde::de::Error::custom)
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Rule {
    nodes: Vec<String>,
    groups: Vec<String>,
    edges: Vec<usize>,
    background: Option<String>,
    #[serde(deserialize_with = "parse_name")]
    icon: Option<Icon>,
    #[serde(deserialize_with = "parse_name")]
    icon_position: Option<IconPosition>,
    fill: Option<String>,
    stroke: Option<String>,
    stroke_width: Option<f64>,
    color: Option<String>,
}

impl Rule {
    // Later rules override only the fields they supply.
    fn apply(&self, target: &mut Style) {
        if let Some(icon) = self.icon {
            target.icon(icon);
        }
        if let Some(position) = self.icon_position {
            target.icon_position(position);
        }
        if let Some(fill) = &self.fill {
            target.fill(fill);
        }
        if let Some(stroke) = &self.stroke {
            target.stroke(stroke);
        }
        if let Some(width) = self.stroke_width {
            target.stroke_width(width);
        }
        if let Some(color) = &self.color {
            target.color(color);
        }
    }
}

fn styles(
    data: &[u8],
    drawing: &Drawing<'_>,
    proxies: &[NodeId],
) -> Result<(Styles, Styles), Box<dyn std::error::Error>> {
    let mut styles = Styles::default();
    let mut members = Styles::default();
    let Some(rules) = serde_json::from_slice::<Presentation>(data)?.style else {
        return Ok((styles, members));
    };
    let geometry = drawing.geometry();
    let nodes: HashMap<_, _> = geometry
        .nodes
        .iter()
        .map(|n| (drawing.node_name(n.id), n.id))
        .collect();
    let groups: HashMap<_, _> = geometry
        .groups
        .iter()
        .map(|g| (drawing.group_name(g.id), g.id))
        .collect();
    // Visible and original IDs occupy separate index spaces.
    let mut originals = HashMap::new();
    if let Some(view) = drawing.view() {
        for &proxy in proxies {
            for &id in &view.origins.nodes[proxy] {
                originals.insert(drawing.original_node(id).0, id);
            }
        }
    }
    for rule in rules {
        if let Some(color) = &rule.background {
            styles.background(color);
        }
        for name in &rule.nodes {
            if let Some(&id) = nodes.get(name.as_str()) {
                rule.apply(styles.node(id));
            } else if let Some(&id) = originals.get(name.as_str()) {
                rule.apply(members.node(id));
            }
        }
        for name in &rule.groups {
            if let Some(&id) = groups.get(name.as_str()) {
                rule.apply(styles.group(id));
            }
        }
        // Project input edge indices onto the visible paths, including merged edges.
        for &id in &rule.edges {
            let visible = match drawing.view() {
                None => id,
                Some(view) => match view.origins.edge_map.get(id) {
                    Some(EdgeTarget::Visible(id)) => *id,
                    _ => continue,
                },
            };
            rule.apply(styles.edge(visible));
        }
    }
    Ok((styles, members))
}

fn scene<'a>(drawing: &'a Drawing<'_>, styles: &'a Styles) -> Svg<'a> {
    let mut svg = Svg::new(
        drawing.geometry(),
        styles,
        |id| drawing.node_text(id),
        |id| drawing.group_text(id),
    );
    if let Some(view) = drawing.view() {
        svg.regions = &view.regions;
    }
    svg
}

pub(super) fn svg(
    drawing: &Drawing<'_>,
    data: &[u8],
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let proxies = drawing.member_proxies();
    let (styles, members) = styles(data, drawing, &proxies)?;
    let mut svg = scene(drawing, &styles);
    if let Some(view) = drawing.view() {
        for id in proxies {
            svg.add_member_grid(view, id, |i| drawing.original_node(i).1, &members)?;
        }
    }
    Ok(svg.to_string().into_bytes())
}

// C4 supplies its own node frames and captions.
fn routes(
    out: &mut String,
    drawing: &Drawing<'_>,
    visible: impl Fn(Rect) -> Rect,
) -> std::fmt::Result {
    scene(drawing, &Styles::default()).routes(out, visible)
}
