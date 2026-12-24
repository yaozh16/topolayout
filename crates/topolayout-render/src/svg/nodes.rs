//! Fit icons, text and optional member layouts inside existing node rectangles.
use super::{COLORS, Label, Style, Svg};
use crate::IconPosition;
use std::fmt::{self, Write};
use topolayout::{Rect, text_width};

pub(super) fn nodes(out: &mut String, drawing: &Svg<'_>) -> fmt::Result {
    let layout = drawing.layout;
    // Distinguish sources, intermediate nodes and sinks.
    let mut incoming = vec![false; layout.nodes.len()];
    let mut outgoing = vec![false; layout.nodes.len()];
    for edge in &layout.edges {
        outgoing[edge.source] = true;
        incoming[edge.target] = true;
    }
    let default = Style::default();
    for node in &layout.nodes {
        let Rect {
            x,
            y,
            width,
            height,
        } = node.bounds;
        let color = match (incoming[node.id], outgoing[node.id]) {
            (false, _) => COLORS[0],
            (true, true) => COLORS[1],
            (true, false) => COLORS[2],
        };
        let name = drawing.nodes[node.id];
        let style = drawing.styles.nodes.get(&node.id).unwrap_or(&default);
        let stroke = style.stroke.as_deref().unwrap_or(color);
        let weight = style.stroke_width.unwrap_or(1.6);
        let fill = style.fill.as_deref().unwrap_or(color);
        let opacity = if style.fill.is_some() { "1" } else { ".08" };
        writeln!(
            out,
            r#"<g transform="translate({x} {y})">
<rect width="{width}" height="{height}" rx="7" fill="white"/>
<rect width="{width}" height="{height}" rx="7" fill="{fill}" fill-opacity="{opacity}" stroke="{stroke}" stroke-width="{weight}"/>"#
        )?;
        if let Some(grid) = drawing.members.get(&node.id) {
            // Reserve a title strip. Scale the whole grid uniformly to fit the proxy.
            let header = (height * 0.36).min(40.);
            content(out, name, style, stroke, width, header)?;
            let scale = ((width * 0.88) / grid.layout.width)
                .min((height - header) * 0.90 / grid.layout.height)
                .min(1.);
            let left = (width - grid.layout.width * scale) / 2.;
            let top = (height + header - grid.layout.height * scale) / 2.;
            writeln!(
                out,
                r#"<g transform="translate({left} {top}) scale({scale})">"#
            )?;
            nodes(out, &grid.drawing())?;
            writeln!(out, "</g>")?;
        } else {
            content(out, name, style, stroke, width, height)?;
        }
        writeln!(out, "</g>")?;
    }
    Ok(())
}

fn content(
    out: &mut String,
    name: &str,
    style: &Style,
    stroke: &str,
    width: f64,
    height: f64,
) -> fmt::Result {
    let ink = style.color.as_deref().unwrap_or("#14334b");
    let mut cx = width / 2.;
    let mut cy = height / 2.;
    let size;
    if let Some(icon) = style.icon {
        let units = text_width(name, 1.14).max(1.);
        let vertical = matches!(style.position, IconPosition::Top | IconPosition::Bottom);
        // Allocate the icon and gap on the axis shared with the label.
        let (span, cross) = if vertical {
            (height, width)
        } else {
            (width, height)
        };
        let side = 20_f64
            .min(cross * 0.6)
            .min(span * if vertical { 0.36 } else { 0.25 });
        let offset = side * 1.4;
        let (dw, dh) = if vertical { (0., offset) } else { (offset, 0.) };
        size = 15_f64
            .min((height - dh) * 0.7)
            .min((width * 0.9 - dw) / units);
        let start = (span - offset - if vertical { size } else { size * units }) / 2.;
        let end = span - side - start;
        let center = (cross - side) / 2.;
        let (left, top) = match style.position {
            IconPosition::Left => {
                cx += dw / 2.;
                (start, center)
            }
            IconPosition::Right => {
                cx -= dw / 2.;
                (end, center)
            }
            IconPosition::Top => {
                cy += dh / 2.;
                (center, start)
            }
            IconPosition::Bottom => {
                cy -= dh / 2.;
                (center, end)
            }
        };
        writeln!(
            out,
            r#"<path data-icon="{}" transform="translate({left} {top}) scale({})" d="{}" stroke="{stroke}" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
            icon.name(),
            side / 20.,
            icon.path()
        )?;
    } else {
        let units: f64 = name
            .chars()
            .map(|c| if c.is_ascii() { 0.68 } else { 1.0 })
            .sum();
        size = 15_f64.min(height * 0.7).min(width * 0.9 / units.max(1.));
    }
    let baseline = cy + size * 0.34;
    writeln!(
        out,
        r#"<text x="{cx}" y="{baseline}" text-anchor="middle" font-size="{size}" font-weight="600" fill="{ink}">{}</text>"#,
        Label(name)
    )
}
