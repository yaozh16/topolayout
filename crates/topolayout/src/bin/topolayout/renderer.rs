//! Apply CLI presentation rules to a layout and draw its SVG.
use serde::Deserialize;
use std::collections::HashMap;
use topolayout::json::{Drawing, StyleSelector};
use topolayout::render::{
    Icon, IconPosition, MembershipLabelConfig, RenderConfig, Style, Styles, Svg, paint,
};

// Geometry fields have already been resolved by PreparedRequest.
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

// Keep partial overrides separate from the renderer's defaults. Multiple
// style rules can configure different parts of the same diagram.
macro_rules! render_rule {
    (fields { $($field:ident: $ty:ty,)* } colors { $($color:ident),* }) => {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct RenderRule {
            $($field: Option<$ty>,)*
            $($color: Option<String>,)*
            palette: Option<[String; 4]>,
            #[serde(rename = "member_grid")]
            _member_grid: Option<serde::de::IgnoredAny>,
            #[serde(rename = "member_spacing")]
            _member_spacing: Option<serde::de::IgnoredAny>,
            #[serde(rename = "member_rank_spacing")]
            _member_rank_spacing: Option<serde::de::IgnoredAny>,
        }

        impl RenderRule {
            fn apply(&self, config: &mut RenderConfig) {
                $(if let Some(value) = &self.$field {
                    config.$field.clone_from(value);
                })*
                $(if let Some(color) = self.$color.as_deref().and_then(paint) {
                    config.$color = color;
                })*
                if let Some(colors) = &self.palette {
                    for (target, value) in config.palette.iter_mut().zip(colors) {
                        if let Some(color) = paint(value) {
                            *target = color;
                        }
                    }
                }
            }
        }
    };
}

render_rule! {
    fields {
        margin: f64,
        min_width: f64,
        min_height: f64,
        font_family: String,
        node_radius: f64,
        node_stroke_width: f64,
        node_fill_opacity: f64,
        node_font_weight: u16,
        group_radius: f64,
        group_stroke_width: f64,
        group_stroke_opacity: f64,
        group_fill_opacity: f64,
        group_font_weight: u16,
        edge_width: f64,
        edge_dash: [f64; 2],
        edge_label_radius: f64,
        edge_label_font_weight: u16,
        jump_halo: f64,
        leader_dash: [f64; 2],
        leader_radius: f64,
        icon_size: f64,
        icon_gap: f64,
        icon_stroke_width: f64,
        icon_cross_ratio: f64,
        icon_width_ratio: f64,
        icon_height_ratio: f64,
        member_header_ratio: f64,
        member_header_max: f64,
        member_width_ratio: f64,
        member_height_ratio: f64,
        region_radius: f64,
        region_fill_opacity: f64,
        region_dash: [f64; 2],
    }
    colors { node_color, node_background, edge_color, edge_label_color, leader_color }
}

// Partial rules inherit the renderer defaults and any earlier overrides.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MembershipLabelRule {
    font_size: Option<f64>,
    margin_x: Option<f64>,
    gap: Option<f64>,
    padding_x: Option<f64>,
    ascent_em: Option<f64>,
    descent_em: Option<f64>,
    width_factor: Option<f64>,
}

impl MembershipLabelRule {
    fn apply(&self, config: &mut MembershipLabelConfig) {
        config.font_size = self.font_size.unwrap_or(config.font_size);
        config.margin_x = self.margin_x.unwrap_or(config.margin_x);
        config.gap = self.gap.unwrap_or(config.gap);
        config.padding_x = self.padding_x.unwrap_or(config.padding_x);
        config.ascent_em = self.ascent_em.unwrap_or(config.ascent_em);
        config.descent_em = self.descent_em.unwrap_or(config.descent_em);
        config.width_factor = self.width_factor.unwrap_or(config.width_factor);
    }
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Rule {
    nodes: StyleSelector<String>,
    groups: StyleSelector<String>,
    edges: StyleSelector<usize>,
    background: Option<String>,
    render: Option<Box<RenderRule>>,
    membership_label: Option<MembershipLabelRule>,
    #[serde(deserialize_with = "parse_name")]
    icon: Option<Icon>,
    #[serde(deserialize_with = "parse_name")]
    icon_position: Option<IconPosition>,
    fill: Option<String>,
    stroke: Option<String>,
    stroke_width: Option<f64>,
    dashed: Option<bool>,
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
        if let Some(dashed) = self.dashed {
            target.dashed(dashed);
        }
        if let Some(color) = &self.color {
            target.color(color);
        }
    }
}

fn styles(
    data: &[u8],
    drawing: &Drawing<'_>,
    proxies: &[usize],
) -> Result<(Styles, Styles), Box<dyn std::error::Error>> {
    let mut styles = Styles::default();
    styles.render = drawing.render_config();
    let mut members = Styles::default();
    let geometry = drawing.geometry();
    for group in &geometry.groups {
        if let Some(layout) = drawing.group_layout(group.id) {
            styles.group(group.id).text_layout(layout.clone());
        }
    }
    for node in &geometry.nodes {
        if let Some(layout) = drawing.node_layout(node.id) {
            styles.node(node.id).text_layout(layout.clone());
        }
    }
    for edge in &geometry.edges {
        if let Some(layout) = drawing.edge_layout(edge.id) {
            styles.edge(edge.id).text_layout(layout.clone());
        }
    }
    let Some(rules) = serde_json::from_slice::<Presentation>(data)?.style else {
        return Ok((styles, members));
    };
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
        if let Some(render) = &rule.render {
            render.apply(&mut styles.render);
        }
        if let Some(label) = &rule.membership_label {
            label.apply(&mut styles.membership_label);
        }
        if let Some(color) = &rule.background {
            styles.background(color);
        }
        for name in drawing.select_nodes(&rule.nodes) {
            if let Some(&id) = nodes.get(name.as_str()) {
                rule.apply(styles.node(id));
            } else if let Some(&id) = originals.get(name.as_str()) {
                rule.apply(members.node(id));
            }
        }
        for name in drawing.select_groups(&rule.groups) {
            if let Some(&id) = groups.get(name.as_str()) {
                rule.apply(styles.group(id));
            }
        }
        // Project input edge indices onto the visible paths, including merged edges.
        for &id in drawing.select_edges(&rule.edges) {
            if let Some(visible) = drawing.visible_edge(id) {
                rule.apply(styles.edge(visible));
            }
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
    for id in proxies {
        svg.add_prepared_members(drawing, id, &members);
    }
    Ok(svg.to_string().into_bytes())
}
