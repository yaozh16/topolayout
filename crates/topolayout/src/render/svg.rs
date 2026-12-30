//! Draw the visible rectangles, complete paths, line jumps and labels of a layout.
mod nodes;
mod shapes;
mod text;

use crate::render::{Arrowheads, Canvas, RenderConfig, Style, Styles, view::MemberGrid};
use crate::{
    EdgeLabelLayout, Endpoint, JumpLayout, LayoutResult, LineJump, Point, Rect, RegionLayout, Side,
    TextConfig, TextLayout,
};
use nodes::nodes;
pub use shapes::NodeShape;
use std::collections::{BTreeSet, HashMap};
use std::fmt::{self, Write};

/// Render existing geometry using application-owned labels and visible IDs.
pub struct Svg<'a> {
    layout: &'a LayoutResult,
    pub(crate) styles: &'a Styles,
    nodes: Vec<&'a str>,
    groups: Vec<&'a str>,
    pub regions: &'a [RegionLayout],
    pub(crate) members: HashMap<usize, MemberGrid<'a>>,
}

impl<'a> Svg<'a> {
    pub fn new(
        layout: &'a LayoutResult,
        styles: &'a Styles,
        node_text: impl Fn(usize) -> &'a str,
        group_text: impl Fn(usize) -> &'a str,
    ) -> Self {
        Self {
            layout,
            styles,
            nodes: layout.nodes.iter().map(|n| node_text(n.id)).collect(),
            groups: layout.groups.iter().map(|g| group_text(g.id)).collect(),
            regions: &[],
            members: HashMap::new(),
        }
    }

    /// Place the layout at (x, y) on a shared canvas. The canvas supplies
    /// the background and the arrow definitions for all of its drawings.
    pub fn draw_into(&self, canvas: &mut Canvas, x: f64, y: f64) -> fmt::Result {
        let out = &mut canvas.body;
        writeln!(out, r#"<g transform="translate({x} {y})">"#)?;
        if self.layout.nodes.is_empty() && self.layout.groups.is_empty() {
            let cfg = TextConfig::node();
            let y = cfg.font_size * cfg.baseline_em;
            writeln!(
                out,
                r#"<text text-anchor="middle" font-size="{}" y="{y}">Empty graph</text>"#,
                cfg.font_size
            )?;
        } else {
            backgrounds(out, self)?;
            let background = &canvas.config.background;
            routes(out, self, |b| b, background, &mut canvas.markers)?;
            nodes(out, self)?;
            labels_with_config(out, self.layout, &self.styles.render, |out, label| {
                caption(out, label, self.styles)
            })?;
        }
        writeln!(out, "</g>")
    }

    /// Draw just the edges for applications with custom node shapes.
    pub fn routes(&self, out: &mut String, visible: impl Fn(Rect) -> Rect) -> fmt::Result {
        let background = &self.styles.render.background;
        routes(out, self, visible, background, &mut BTreeSet::new())
    }
}

impl fmt::Display for Svg<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let layout = self.layout;
        let cfg = &self.styles.render;
        let w = (layout.width + 2. * cfg.margin).ceil().max(cfg.min_width);
        let h = (layout.height + 2. * cfg.margin).ceil().max(cfg.min_height);
        let mut canvas = Canvas::new(w, h);
        canvas.config.clone_from(cfg);
        self.draw_into(
            &mut canvas,
            (w - layout.width) / 2.,
            (h - layout.height) / 2.,
        )?;
        canvas.fmt(f)
    }
}

/// Draw ordinary labels or use custom captions at the reserved positions.
pub fn labels(
    out: &mut String,
    layout: &LayoutResult,
    draw: impl Fn(&mut String, &EdgeLabelLayout) -> fmt::Result,
) -> fmt::Result {
    labels_with_config(out, layout, &RenderConfig::default(), draw)
}

fn labels_with_config(
    out: &mut String,
    layout: &LayoutResult,
    cfg: &RenderConfig,
    draw: impl Fn(&mut String, &EdgeLabelLayout) -> fmt::Result,
) -> fmt::Result {
    for label in layout.edges.iter().filter_map(|e| e.label.as_deref()) {
        if let Some([Point { x, y }, end]) = label.leader() {
            writeln!(
                out,
                r##"<path d="M{x} {y} L{} {}" stroke="{}" stroke-dasharray="{} {}"/><circle cx="{x}" cy="{y}" r="{}" fill="{}"/>"##,
                end.x,
                end.y,
                cfg.leader_color,
                cfg.leader_dash[0],
                cfg.leader_dash[1],
                cfg.leader_radius,
                cfg.edge_color
            )?;
        }
        draw(out, label)?;
    }
    Ok(())
}

// Keep even the short lines of a multiline caption close to its vertical path.
pub(crate) fn caption_anchor(
    label: &EdgeLabelLayout,
    padding: f64,
    width: f64,
) -> (f64, &'static str) {
    let b = label.bounds;
    let inset = padding.min(((b.width - width) / 2.).max(0.));
    if label.leader().is_none() {
        if label.anchor.x < b.x {
            return (b.x + inset, "start");
        }
        if label.anchor.x > b.right() {
            return (b.right() - inset, "end");
        }
    }
    (b.x + b.width / 2., "middle")
}

fn caption(out: &mut String, label: &EdgeLabelLayout, styles: &Styles) -> fmt::Result {
    let cfg = &styles.render;
    let style = styles.edges.get(&label.edge);
    let b = label.bounds;
    let ink = style
        .and_then(|s| s.color.as_deref())
        .unwrap_or(&cfg.edge_label_color);
    if let Some(fill) = style.and_then(|s| s.fill.as_deref()) {
        writeln!(
            out,
            r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{fill}"/>"#,
            b.x, b.y, b.width, b.height, cfg.edge_label_radius
        )?;
    }
    let measured;
    let layout = if let Some(layout) = style.and_then(|s| s.text.as_deref()) {
        layout
    } else {
        measured = TextLayout::measure(&label.text.join("\n"), &TextConfig::edge_label())
            .map_err(|_| fmt::Error)?;
        &measured
    };
    let fit = text::Fitted::new(layout, b.width, b.height);
    fit.draw_at(
        out,
        caption_anchor(label, layout.config.padding_x, fit.width),
        b.y + b.height / 2.,
        ink,
        cfg.edge_label_font_weight,
    )
}

// Identifiers are user text. Keep them out of XML markup and attributes.
pub struct Label<'a>(pub &'a str);

impl fmt::Display for Label<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        for c in self.0.chars() {
            match c {
                '&' => out.write_str("&amp;")?,
                '<' => out.write_str("&lt;")?,
                '>' => out.write_str("&gt;")?,
                '\n' | '\r' | '\t' => out.write_char(' ')?,
                '\0'..='\u{1f}' | '\u{fffe}' | '\u{ffff}' => out.write_char('\u{fffd}')?,
                _ => out.write_char(c)?,
            }
        }
        Ok(())
    }
}

fn backgrounds(out: &mut String, drawing: &Svg<'_>) -> fmt::Result {
    let cfg = &drawing.styles.render;
    let colors = &cfg.palette;
    // Draw larger groups first so their fills stay behind nested groups.
    let mut groups: Vec<_> = drawing.layout.groups.iter().collect();
    let area = |b: Rect| b.width * b.height;
    groups.sort_by(|a, b| area(b.bounds).total_cmp(&area(a.bounds)));
    for (i, group) in groups.iter().enumerate() {
        let Rect {
            x,
            y,
            width,
            height,
        } = group.bounds;
        let default = Style::default();
        let style = drawing.styles.groups.get(&group.id).unwrap_or(&default);
        let color = style.stroke.as_deref().unwrap_or(&colors[i % colors.len()]);
        let ink = style.color.as_deref().unwrap_or(color);
        let fill = style.fill.as_deref().unwrap_or(color);
        let opacity = if style.fill.is_some() {
            1.
        } else {
            cfg.group_fill_opacity
        };
        let outline = if style.stroke.is_some() {
            1.
        } else {
            cfg.group_stroke_opacity
        };
        let weight = style.stroke_width.unwrap_or(cfg.group_stroke_width);
        let radius = cfg.group_radius;
        writeln!(
            out,
            r#"<g transform="translate({x} {y})" fill="{ink}">
<rect width="{width}" height="{height}" rx="{radius}" fill="{fill}" fill-opacity="{opacity}" stroke="{color}" stroke-opacity="{outline}" stroke-width="{weight}"/>"#
        )?;
        // Svg::new can also supply a caption for geometry built outside Diagram.
        let measured;
        let title = if let Some(layout) = style.text.as_deref() {
            layout
        } else {
            measured = TextLayout::measure(drawing.groups[group.id], &TextConfig::group())
                .map_err(|_| fmt::Error)?;
            &measured
        };
        let h = title.size.height.min(height);
        let fit = text::Fitted::new(title, width.min(title.size.width), h);
        let inset = title.config.padding_x.min((width - fit.width) / 2.);
        fit.draw_at(out, (inset, "start"), h / 2., ink, cfg.group_font_weight)?;
        writeln!(out, "</g>")?;
    }
    for (i, region) in drawing.regions.iter().enumerate() {
        let color = &colors[(i + 2) % colors.len()];
        let label = Label(&region.name);
        let config = drawing.styles.membership_label;
        for &frame in &region.areas {
            let Rect {
                x,
                y,
                width,
                height,
            } = frame;
            // Keep the membership name visible above the frame when there
            // is space between it and the preceding cards or routes.
            let (baseline, caption) = config.placement(&region.name, frame);
            if caption.y >= 0.
                && caption.width + 2. * config.margin_x <= width
                && drawing
                    .layout
                    .nodes
                    .iter()
                    .all(|n| !n.bounds.overlaps(caption))
                && drawing
                    .layout
                    .edges
                    .iter()
                    .all(|e| e.points.windows(2).all(|p| !caption.crosses(p[0], p[1])))
            {
                writeln!(
                    out,
                    r#"<text x="{}" y="{}" fill="{color}" font-size="{}" font-weight="{}">{label}</text>"#,
                    baseline.x, baseline.y, config.font_size, cfg.group_font_weight
                )?;
            }
            writeln!(
                out,
                r#"<rect x="{x}" y="{y}" width="{width}" height="{height}" rx="{}" fill="{color}" fill-opacity="{}" stroke="{color}" stroke-dasharray="{} {}"><title>{label}</title></rect>"#,
                cfg.region_radius, cfg.region_fill_opacity, cfg.region_dash[0], cfg.region_dash[1]
            )?;
        }
    }
    Ok(())
}

fn routes(
    out: &mut String,
    drawing: &Svg<'_>,
    visible: impl Fn(Rect) -> Rect,
    background: &str,
    markers: &mut BTreeSet<String>,
) -> fmt::Result {
    let layout = drawing.layout;
    let contact = |id: usize, p: Point| {
        let node = match layout.endpoint(id) {
            Endpoint::Group(group) => return (p, Label(drawing.groups[group])),
            Endpoint::Region(set) => {
                let name = drawing.regions.get(set).map_or("", |r| r.name.as_str());
                return (p, Label(name));
            }
            Endpoint::Node(node) => node,
        };
        let b = visible(layout.nodes[node].bounds);
        let point = Point {
            x: p.x.clamp(b.x, b.right()),
            y: p.y.clamp(b.y, b.bottom()),
        };
        let shape = drawing
            .styles
            .nodes
            .get(&node)
            .map(|s| s.shape)
            .unwrap_or_default();
        (shape.contact(b, point), Label(drawing.nodes[node]))
    };
    let mut jumps = layout.jumps.iter().peekable();
    let mut corners = layout.rounded_corners_with_bounds(&visible).peekable();
    let mut arcs = String::new();
    let mut overlays = String::new();
    let cfg = &drawing.styles.render;
    let size = layout.options.arrow_size;
    let half = size / 2.;
    // A canvas can contain layers with different arrow sizes and stroke colors.
    let marker = |color: &str| {
        let hex = color.trim_start_matches('#');
        if size == crate::LayoutOptions::default().arrow_size {
            format!("arrow-{hex}")
        } else {
            format!("arrow-{hex}-{size}")
        }
    };
    for edge in &layout.edges {
        let style = drawing.styles.edges.get(&edge.id);
        let arrows = style.map(|s| s.arrows).unwrap_or_default();
        if arrows == Arrowheads::None {
            continue;
        }
        let color = style
            .and_then(|s| s.stroke.as_deref())
            .unwrap_or(&cfg.edge_color);
        let id = marker(color);
        if arrows == Arrowheads::Both && markers.insert(format!("{id}-start")) {
            writeln!(
                out,
                r#"<defs><marker id="{id}-start" markerWidth="{size}" markerHeight="{size}" refX="0" refY="{half}" markerUnits="userSpaceOnUse" orient="auto"><path d="M{size} 0L0 {half}L{size} {size}Z" fill="{color}"/></marker></defs>"#
            )?;
        }
        if !markers.contains(&id) {
            writeln!(
                out,
                r#"<defs><marker id="{id}" markerWidth="{size}" markerHeight="{size}" refX="{size}" refY="{half}" markerUnits="userSpaceOnUse" orient="auto"><path d="M0 0L{size} {half}L0 {size}Z" fill="{color}"/></marker></defs>"#
            )?;
            markers.insert(id);
        }
    }
    write!(
        out,
        r#"<g fill="none" stroke="{}" stroke-width="{}" stroke-linejoin="round">"#,
        cfg.edge_color, cfg.edge_width
    )?;
    let dashed = format!(
        r#" stroke-dasharray="{} {}""#,
        cfg.edge_dash[0], cfg.edge_dash[1]
    );
    for edge in &layout.edges {
        let default = Style::default();
        let style = drawing.styles.edges.get(&edge.id).unwrap_or(&default);
        let start = edge.points[0];
        let arc_start = arcs.len();
        let (a, source) = contact(edge.source, start);
        write!(out, "\n<path d=\"M{},{}", a.x, a.y)?;
        if a != start {
            write!(out, " L{},{}", start.x, start.y)?;
        }
        // Jump records are already sorted in path order across all visible edges.
        for (i, points) in edge.points.windows(2).enumerate() {
            let (a, b) = (points[0], points[1]);
            while let Some(jump) = jumps.next_if(|j| j.edge == edge.id && j.segment == i) {
                crossing(out, &mut arcs, a, b, jump)?;
            }
            if let Some(c) = corners.next_if(|c| c.edge == edge.id && c.point == i + 1) {
                let r = c.radius;
                write!(
                    out,
                    " L{},{} A{r} {r} 0 0 {} {},{}",
                    c.start.x,
                    c.start.y,
                    u8::from(c.clockwise),
                    c.end.x,
                    c.end.y
                )?;
            } else {
                write!(out, " L{},{}", b.x, b.y)?;
            }
        }
        let end = edge.points[edge.points.len() - 1];
        let (b, target) = contact(edge.target, end);
        if b != end {
            write!(out, " L{},{}", b.x, b.y)?;
        }
        out.push('"');
        let ink = style.stroke.as_deref().unwrap_or(&cfg.edge_color);
        let marker = marker(ink);
        if let Some(color) = &style.stroke {
            write!(out, r#" stroke="{color}""#)?;
        }
        if let Some(width) = style.stroke_width {
            write!(out, r#" stroke-width="{width}""#)?;
        }
        let dash = if style.dashed { dashed.as_str() } else { "" };
        out.push_str(dash);
        if style.arrows == Arrowheads::Both {
            write!(out, r#" marker-start="url(#{marker}-start)""#)?;
        }
        if style.arrows != Arrowheads::None {
            write!(out, r#" marker-end="url(#{marker})""#)?;
        }
        let symbol = match style.arrows {
            Arrowheads::None => "—",
            Arrowheads::End => "→",
            Arrowheads::Both => "↔",
        };
        write!(out, "><title>{source} {symbol} {target}</title></path>")?;
        if arcs.len() > arc_start
            && (style.stroke.is_some() || style.stroke_width.is_some() || style.dashed)
        {
            let path = &arcs[arc_start..];
            let width = style.stroke_width.unwrap_or(cfg.edge_width);
            writeln!(
                overlays,
                r#"<path d="{path}" stroke="{background}" stroke-width="{}"/><path d="{path}" stroke="{ink}" stroke-width="{width}"{dash}/>"#,
                width + 2. * cfg.jump_halo
            )?;
            arcs.truncate(arc_start);
        }
    }
    // Paint the halo last so both edge orders give the same crossing.
    if !arcs.is_empty() {
        write!(
            out,
            r#"
<path d="{arcs}" stroke="{background}" stroke-width="{}"/>
<path d="{arcs}"/>"#,
            cfg.edge_width + 2. * cfg.jump_halo
        )?;
    }
    out.push_str(&overlays);
    out.push_str("\n</g>\n");
    Ok(())
}

fn crossing(
    out: &mut String,
    arcs: &mut String,
    a: Point,
    b: Point,
    jump: &JumpLayout,
) -> fmt::Result {
    let Point { x, y } = jump.center;
    let r = jump.radius;
    let (dx, dy, sweep) = if a.y == b.y {
        (
            r.copysign(b.x - a.x),
            0.0,
            (b.x > a.x) == (jump.side == Side::Top),
        )
    } else {
        (
            0.0,
            r.copysign(b.y - a.y),
            (b.y > a.y) == (jump.side == Side::Right),
        )
    };
    write!(out, " L{},{}", x - dx, y - dy)?;
    if jump.style == LineJump::Gap {
        return write!(out, " M{},{}", x + dx, y + dy);
    }
    let arc = format!(" A{r} {r} 0 0 {} {},{}", u8::from(sweep), x + dx, y + dy);
    out.push_str(&arc);
    write!(arcs, "M{},{}{arc}", x - dx, y - dy)
}
