//! Fit icons, text and optional member layouts inside existing node rectangles.
use super::{Style, Svg};
use crate::render::{Icon, IconPosition, NodeShape, RenderConfig};
use crate::{Rect, Size, TextConfig, TextLayout, layout::tracks::Tracks};
use std::fmt::{self, Write};

pub(super) fn nodes(out: &mut String, drawing: &Svg<'_>) -> fmt::Result {
    let layout = drawing.layout;
    let cfg = &drawing.styles.render;
    let base = &cfg.node_background;
    // Distinguish sources, intermediate nodes and sinks.
    let mut incoming = vec![false; layout.nodes.len()];
    let mut outgoing = vec![false; layout.nodes.len()];
    for edge in &layout.edges {
        if let Some(flag) = outgoing.get_mut(edge.source) {
            *flag = true;
        }
        if let Some(flag) = incoming.get_mut(edge.target) {
            *flag = true;
        }
    }
    let default = Style::default();
    for node in &layout.nodes {
        let Rect {
            x,
            y,
            width,
            height,
        } = node.bounds;
        let color = &cfg.palette[match (incoming[node.id], outgoing[node.id]) {
            (false, _) => 0,
            (true, true) => 1,
            (true, false) => 2,
        }];
        let name = drawing.nodes[node.id];
        let style = drawing.styles.nodes.get(&node.id).unwrap_or(&default);
        let stroke = style.stroke.as_deref().unwrap_or(color);
        let weight = style.stroke_width.unwrap_or(cfg.node_stroke_width);
        let fill = style.fill.as_deref().unwrap_or(color);
        let opacity = if style.fill.is_some() {
            1.
        } else {
            cfg.node_fill_opacity
        };
        let frame = style.shape.frame(width, height, cfg.node_radius);
        writeln!(
            out,
            r#"<g transform="translate({x} {y})">
<{frame} fill="{base}"/>
<{frame} fill="{fill}" fill-opacity="{opacity}" stroke="{stroke}" stroke-width="{weight}"/>"#
        )?;
        if let Some(detail) = style.shape.detail(width, height) {
            writeln!(
                out,
                r#"<path d="{detail}" fill="none" stroke="{stroke}" stroke-width="{weight}"/>"#
            )?;
        }
        if let Some(grid) = drawing.members.get(&node.id) {
            // Reserve a title strip. Scale the whole grid uniformly to fit the proxy.
            let mut header = (height * cfg.member_header_ratio).min(cfg.member_header_max);
            if let Some(text) = style.node_text()
                && text.config.height == crate::Dimension::Auto
            {
                header = header.max(text.size.height).min(height);
            }
            let (_, title, body) = Tracks::pair(
                Size {
                    width,
                    height: header,
                },
                Size {
                    width,
                    height: height - header,
                },
                false,
                0.,
            );
            content(out, cfg, name, style, stroke, title.width, title.height)?;
            let scale = (body.width * cfg.member_width_ratio / grid.layout.width)
                .min(body.height * cfg.member_height_ratio / grid.layout.height)
                .min(1.);
            let left = body.x + (body.width - grid.layout.width * scale) / 2.;
            let top = body.y + (body.height - grid.layout.height * scale) / 2.;
            writeln!(
                out,
                r#"<g transform="translate({left} {top}) scale({scale})">"#
            )?;
            nodes(out, &grid.drawing())?;
            writeln!(out, "</g>")?;
        } else {
            content(out, cfg, name, style, stroke, width, height)?;
        }
        writeln!(out, "</g>")?;
    }
    Ok(())
}

fn content(
    out: &mut String,
    cfg: &RenderConfig,
    name: &str,
    style: &Style,
    stroke: &str,
    width: f64,
    height: f64,
) -> fmt::Result {
    let ink = style.color.as_deref().unwrap_or(&cfg.node_color);
    // Fixed, unstyled rectangles use the same metrics as explicitly measured text.
    let measured;
    let text = if let Some(layout) = style.node_text() {
        layout
    } else {
        measured = TextLayout::measure(name, &TextConfig::node()).map_err(|_| fmt::Error)?;
        &measured
    };
    let mut cx = width / 2.;
    let mut cy = height / 2.;
    if style.shape == NodeShape::Cylinder {
        cy += 4.;
    }
    let fit;
    if let Some(icon) = style.icon {
        let vertical = !style.position.horizontal();
        let (span, cross, ratio) = if vertical {
            (height, width, cfg.icon_height_ratio)
        } else {
            (width, height, cfg.icon_width_ratio)
        };
        // Scale the gap with the symbol when the available space is tight.
        let side = cfg
            .icon_size
            .min(cross * cfg.icon_cross_ratio)
            .min(span * ratio);
        let offset = if cfg.icon_size > 0. {
            side + cfg.icon_gap * side / cfg.icon_size
        } else {
            0.
        };
        let (dw, dh) = if vertical { (0., offset) } else { (offset, 0.) };
        fit = super::text::Fitted::new(text, width - dw, height - dh);
        let symbol = Size {
            width: side,
            height: side,
        };
        let lines = Size {
            width: fit.width,
            height: fit.height,
        };
        let (size, image, label) = match style.position {
            IconPosition::Left | IconPosition::Top => {
                Tracks::pair(symbol, lines, !vertical, offset - side)
            }
            IconPosition::Right | IconPosition::Bottom => {
                let (size, label, image) = Tracks::pair(lines, symbol, !vertical, offset - side);
                (size, image, label)
            }
        };
        let left = (width - size.width) / 2. + image.x;
        let top = (height - size.height) / 2. + image.y;
        cx += label.x + (label.width - size.width) / 2.;
        cy += label.y + (label.height - size.height) / 2.;
        writeln!(
            out,
            r#"<path data-icon="{}" transform="translate({left} {top}) scale({})" d="{}" stroke="{stroke}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
            icon.name(),
            side / Icon::VIEW_BOX_SIZE,
            icon.path(),
            cfg.icon_stroke_width
        )?;
    } else {
        fit = super::text::Fitted::new(text, width, height);
    }
    fit.draw(out, cx, cy, ink, cfg.node_font_weight)
}
