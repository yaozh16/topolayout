//! Draw the visible rectangles, complete paths, line jumps and labels of a layout.
mod nodes;

use crate::{Canvas, Style, Styles, view::MemberGrid};
use nodes::nodes;
use std::collections::{BTreeSet, HashMap};
use std::fmt::{self, Write};
use topolayout::{
    EdgeLabel, EdgeLabelLayout, JumpLayout, LayoutResult, LineJump, Point, Rect, RegionLayout,
    Side, text_width,
};

// Use the same group and node colors as the example gallery.
const COLORS: [&str; 4] = ["#007e73", "#3866b1", "#8053a3", "#be622e"];

/// Render existing geometry using application-owned labels and visible IDs.
pub struct Svg<'a> {
    layout: &'a LayoutResult,
    styles: &'a Styles,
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
            out.push_str("<text text-anchor=\"middle\" y=\"5\">Empty graph</text>\n");
        } else {
            backgrounds(out, self)?;
            let background = canvas.background.as_deref().unwrap_or("white");
            routes(out, self, |b| b, background, &mut canvas.markers)?;
            nodes(out, self)?;
            labels(out, self.layout, |out, label| {
                caption(out, label, self.styles.edges.get(&label.edge))
            })?;
        }
        writeln!(out, "</g>")
    }

    /// Draw just the edges for applications with custom node shapes.
    pub fn routes(&self, out: &mut String, visible: impl Fn(Rect) -> Rect) -> fmt::Result {
        let background = self.styles.background.as_deref().unwrap_or("white");
        routes(out, self, visible, background, &mut BTreeSet::new())
    }
}

impl fmt::Display for Svg<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let layout = self.layout;
        let w = (layout.width + 48.0).ceil().max(160.0);
        let h = (layout.height + 48.0).ceil().max(88.0);
        let mut canvas = Canvas::new(w, h);
        canvas.background.clone_from(&self.styles.background);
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
    for label in layout.edges.iter().filter_map(|e| e.label.as_deref()) {
        if let Some([Point { x, y }, end]) = label.leader() {
            writeln!(
                out,
                r##"<path d="M{x} {y} L{} {}" stroke="#70859a" stroke-dasharray="3 2"/><circle cx="{x}" cy="{y}" r="2.5" fill="#325877"/>"##,
                end.x, end.y
            )?;
        }
        draw(out, label)?;
    }
    Ok(())
}

fn caption(out: &mut String, label: &EdgeLabelLayout, style: Option<&Style>) -> fmt::Result {
    let b = label.bounds;
    let cx = b.x + b.width / 2.;
    let ink = style.and_then(|s| s.color.as_deref()).unwrap_or("#243851");
    if let Some(fill) = style.and_then(|s| s.fill.as_deref()) {
        writeln!(
            out,
            r#"<rect x="{}" y="{}" width="{}" height="{}" rx="6" fill="{fill}"/>"#,
            b.x, b.y, b.width, b.height
        )?;
    }
    // Only shrink the type when an explicit box cannot hold the default size.
    let width = label
        .text
        .iter()
        .map(|s| text_width(s, EdgeLabel::FONT_SIZE))
        .fold(0., f64::max);
    let height = label.text.len() as f64 * EdgeLabel::LINE_HEIGHT;
    let scale = 1_f64.min(b.height / height).min(b.width / width.max(1.));
    let size = EdgeLabel::FONT_SIZE * scale;
    let mut y = b.y + (b.height - height * scale) / 2. + size + scale;
    for line in &label.text {
        writeln!(
            out,
            r##"<text x="{cx}" y="{y}" text-anchor="middle" font-size="{size}" fill="{ink}" xml:space="preserve">{}</text>"##,
            Label(line)
        )?;
        y += EdgeLabel::LINE_HEIGHT * scale;
    }
    Ok(())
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
        let color = style.stroke.as_deref().unwrap_or(COLORS[i % COLORS.len()]);
        let ink = style.color.as_deref().unwrap_or(color);
        let fill = style.fill.as_deref().unwrap_or(color);
        let opacity = if style.fill.is_some() { "1" } else { ".05" };
        let outline = if style.stroke.is_some() { "1" } else { ".55" };
        let weight = style.stroke_width.unwrap_or(1.);
        let text = drawing.groups[group.id];
        let label = Label(text);
        let size = 11_f64.min((width - 16.).max(1.) / text_width(text, 1.1).max(1.));
        writeln!(
            out,
            r#"<g transform="translate({x} {y})" fill="{ink}">
<rect width="{width}" height="{height}" rx="10" fill="{fill}" fill-opacity="{opacity}" stroke="{color}" stroke-opacity="{outline}" stroke-width="{weight}"/>
<text x="8" y="12" font-size="{size}" font-weight="bold">{label}</text>
</g>"#
        )?;
    }
    for (i, region) in drawing.regions.iter().enumerate() {
        let color = COLORS[(i + 2) % COLORS.len()];
        let label = Label(&region.name);
        for &Rect {
            x,
            y,
            width,
            height,
        } in &region.areas
        {
            writeln!(
                out,
                r#"<rect x="{x}" y="{y}" width="{width}" height="{height}" rx="8" fill="{color}" fill-opacity=".14" stroke="{color}" stroke-dasharray="4 3"><title>{label}</title></rect>"#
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
    colors: &mut BTreeSet<String>,
) -> fmt::Result {
    let layout = drawing.layout;
    let contact = |id: usize, p: Point| {
        let b = visible(layout.nodes[id].bounds);
        Point {
            x: p.x.clamp(b.x, b.right()),
            y: p.y.clamp(b.y, b.bottom()),
        }
    };
    let mut jumps = layout.jumps.iter().peekable();
    let mut corners = layout.rounded_corners_with_bounds(&visible).peekable();
    let mut arcs = String::new();
    let mut overlays = String::new();
    for edge in &layout.edges {
        if let Some(color) = drawing
            .styles
            .edges
            .get(&edge.id)
            .and_then(|s| s.stroke.as_deref())
            && !colors.contains(color)
        {
            colors.insert(color.to_owned());
            writeln!(
                out,
                r#"<defs><marker id="arrow-{}" markerWidth="8" markerHeight="8" refX="8" refY="4" markerUnits="userSpaceOnUse" orient="auto"><path d="M0 0L8 4L0 8Z" fill="{color}"/></marker></defs>"#,
                &color[1..]
            )?;
        }
    }
    out.push_str(
        r##"<g fill="none" stroke="#325877" stroke-width="1.8" stroke-linejoin="round">"##,
    );
    for edge in &layout.edges {
        let default = Style::default();
        let style = drawing.styles.edges.get(&edge.id).unwrap_or(&default);
        let start = edge.points[0];
        let arc_start = arcs.len();
        let a = contact(edge.source, start);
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
        let b = contact(edge.target, end);
        if b != end {
            write!(out, " L{},{}", b.x, b.y)?;
        }
        let source = Label(drawing.nodes[edge.source]);
        let target = Label(drawing.nodes[edge.target]);
        out.push('"');
        let mut marker = "arrow".to_owned();
        if let Some(color) = &style.stroke {
            write!(out, r#" stroke="{color}""#)?;
            write!(marker, "-{}", &color[1..])?;
        }
        if let Some(width) = style.stroke_width {
            write!(out, r#" stroke-width="{width}""#)?;
        }
        write!(
            out,
            r#" marker-end="url(#{marker})"><title>{source} → {target}</title></path>"#
        )?;
        if arcs.len() > arc_start && (style.stroke.is_some() || style.stroke_width.is_some()) {
            let path = &arcs[arc_start..];
            let ink = style.stroke.as_deref().unwrap_or("#325877");
            let width = style.stroke_width.unwrap_or(1.8);
            writeln!(
                overlays,
                r#"<path d="{path}" stroke="{background}" stroke-width="{}"/><path d="{path}" stroke="{ink}" stroke-width="{width}"/>"#,
                width + 4.
            )?;
            arcs.truncate(arc_start);
        }
    }
    // Paint the halo last so both edge orders give the same crossing.
    if !arcs.is_empty() {
        write!(
            out,
            r#"
<path d="{arcs}" stroke="{background}" stroke-width="6"/>
<path d="{arcs}"/>"#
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
