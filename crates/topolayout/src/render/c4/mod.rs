//! Draw C4 cards, boundaries and annotations on the shared routing geometry.
mod content;
mod icons;
mod text;

use crate::render::{Label, Styles, Svg, labels};
use crate::{EdgeLabel, LayoutError, LayoutResult, Rect, Size, TextConfig, text_width};
pub use content::{Caption, Config, Content, Item};
use icons::Icon;
use std::fmt::{self, Write};
use text::Block;

struct Card {
    icon: Icon,
    body: Block,
    note: Block,
    size: Size,
}

impl Card {
    fn new(item: &Item<'_>, cfg: &Config) -> Result<Self, LayoutError> {
        let mut body = Block::default();
        let mut note = Block::default();
        let technology = if item.technology.is_empty() {
            item.kind.to_owned()
        } else {
            format!("{} · {}", item.kind, item.technology)
        };
        body.add(
            cfg,
            item.name,
            cfg.name_size,
            true,
            "currentColor",
            cfg.card_text_width,
        )?;
        body.add(
            cfg,
            &technology,
            cfg.kind_size,
            false,
            "currentColor",
            cfg.card_text_width,
        )?;
        if !item.description.is_empty() {
            body.height += cfg.description_gap;
        }
        body.add(
            cfg,
            item.description,
            cfg.body_size,
            false,
            "#35495e",
            cfg.card_text_width,
        )?;
        let mut size = body.padded(cfg.card_padding_x, cfg.card_padding_y);
        size.width = size.width.max(cfg.card_min_width);
        let icon = Icon::for_kind(item.kind);
        size.height += icon.extra_height();
        // Reserve room for a right-hand note without introducing a graph node.
        if !item.note.is_empty() {
            note.add(
                cfg,
                item.note,
                cfg.body_size,
                false,
                "#705726",
                cfg.note_width,
            )?;
            size.width += note.width.ceil() + 2. * cfg.note_padding + cfg.note_gap;
            size.height = size.height.max(note.height + 2. * cfg.note_padding);
        }
        size.width += 2. * cfg.route_inset;
        size.height += 2. * cfg.route_inset;
        Ok(Self {
            icon,
            body,
            note,
            size,
        })
    }

    fn draw(&self, out: &mut String, b: Rect, cfg: &Config) -> fmt::Result {
        let ink = self.icon.ink();
        writeln!(
            out,
            r#"<g transform="translate({} {})" color="{ink}">"#,
            b.x + cfg.route_inset,
            b.y + cfg.route_inset
        )?;
        let (mut w, h) = (
            b.width - 2. * cfg.route_inset,
            b.height - 2. * cfg.route_inset,
        );
        if self.note.width > 0. {
            let nw = self.note.width.ceil() + 2. * cfg.note_padding;
            w -= nw + cfg.note_gap;
            let x = w + cfg.note_gap;
            writeln!(
                out,
                r##"<rect x="{x}" width="{nw}" height="{h}" fill="#fffbeb" stroke="#e5c57a" rx="5"/>"##
            )?;
            self.note
                .draw(out, x + nw / 2., (h - self.note.height) / 2.)?;
        }
        self.icon.draw(out, w, h)?;
        let y = (h - self.body.height) / 2. + self.icon.text_offset();
        self.body.draw(out, w / 2., y)?;
        out.push_str("</g>\n");
        Ok(())
    }
}

/// Measure once, then reuse the same presentation for each candidate layout.
pub struct Artwork<'a> {
    content: Content<'a>,
    config: Config,
    cards: Vec<Card>,
    captions: Vec<Block>,
    styles: Styles,
    title: Block,
    legend: Block,
}

impl<'a> Artwork<'a> {
    pub fn new(content: Content<'a>, config: Config) -> Result<Self, LayoutError> {
        let mut title = Block::default();
        title.add(
            &config,
            content.title,
            config.title_size,
            true,
            "#132d4a",
            config.title_width,
        )?;
        let mut legend = Block::default();
        legend.add(
            &config,
            content.legend,
            config.body_size,
            false,
            "currentColor",
            config.legend_width,
        )?;
        let cards = content
            .nodes
            .iter()
            .map(|item| Card::new(item, &config))
            .collect::<Result<_, _>>()?;
        let mut captions = Vec::with_capacity(content.relations.len());
        for r in &content.relations {
            let mut b = Block::default();
            b.add(
                &config,
                r.label,
                config.body_size,
                false,
                "#243851",
                config.caption_width,
            )?;
            b.add(
                &config,
                r.technology,
                config.technology_size,
                false,
                "#526983",
                config.caption_width,
            )?;
            captions.push(b);
        }
        Ok(Self {
            content,
            config,
            cards,
            captions,
            styles: Styles::default(),
            title,
            legend,
        })
    }

    /// Style a relationship route in declaration order.
    pub fn edge_style(&mut self, id: usize) -> &mut crate::render::Style {
        self.styles.edge(id)
    }

    pub fn sizes(&self) -> impl Iterator<Item = Size> + '_ {
        self.cards.iter().map(|card| card.size)
    }

    pub fn captions(&self) -> impl Iterator<Item = EdgeLabel> + '_ {
        self.captions.iter().map(Block::caption)
    }

    /// Draw the layout computed with [Self::sizes] and [Self::captions].
    pub fn svg(&self, layout: &LayoutResult) -> Result<Vec<u8>, fmt::Error> {
        let diagram = &self.content;
        let cfg = &self.config;
        let header = if self.title.height > 0. {
            self.title.height + cfg.title_gap
        } else {
            0.
        };
        let footer = if self.legend.height > 0. {
            self.legend.height + 2. * cfg.legend_padding_y + cfg.legend_gap
        } else {
            0.
        };
        let w = layout
            .width
            .max(self.title.width)
            .max(self.legend.width + 2. * cfg.legend_padding_x)
            .ceil()
            + 2. * cfg.margin_x;
        let h = (layout.height + header + footer).ceil() + 2. * cfg.margin_y;
        let cx = w / 2.;
        let x = cx - layout.width / 2.;
        let y = header + cfg.margin_y;
        let font = if diagram.font.is_empty() {
            "sans-serif".into()
        } else {
            format!(
                "{}, sans-serif",
                Label(diagram.font).to_string().replace('"', "&quot;")
            )
        };
        let mut out = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" font-family="{font}" text-anchor="middle">
<title>{}</title>
<rect width="100%" height="100%" fill="white"/>
"##,
            Label(diagram.title)
        );
        self.title.draw(&mut out, cx, cfg.title_top)?;
        if footer > 0. {
            let lw = self.legend.width.ceil() + 2. * cfg.legend_padding_x;
            let lh = self.legend.height + 2. * cfg.legend_padding_y;
            let ly = h - lh - cfg.legend_bottom;
            let color = crate::render::style::paint(diagram.legend_text)
                .unwrap_or_else(|| "#334155".into());
            let bg = crate::render::style::paint(diagram.legend_fill)
                .unwrap_or_else(|| "#f1f5f9".into());
            let border = crate::render::style::paint(diagram.legend_border)
                .unwrap_or_else(|| "#cbd5e1".into());
            writeln!(
                out,
                r#"<g color="{color}"><rect x="{}" y="{ly}" width="{lw}" height="{lh}" rx="6" fill="{bg}" stroke="{border}"/>"#,
                cx - lw / 2.
            )?;
            self.legend.draw(&mut out, cx, ly + cfg.legend_padding_y)?;
            out.push_str("</g>\n");
        }
        writeln!(out, r#"<g transform="translate({x} {y})">"#)?;
        for g in &layout.groups {
            let item = &diagram.groups[g.id];
            let b = g.bounds;
            let kind = if item.description.is_empty() {
                item.kind
            } else {
                item.description
            };
            let text = format!("{} · {kind}", item.name);
            let em = text_width(&text, cfg.heading_factor);
            let (left, space) = heading_space(layout, b, em * cfg.body_size, cfg);
            let size = cfg.body_size.min(space / em);
            writeln!(
                out,
                r##"<rect x="{}" y="{}" width="{}" height="{}" rx="14" fill="#e8f0fc" fill-opacity=".32" stroke="#7791ad" stroke-dasharray="7 4"/>
<text x="{left}" y="{}" text-anchor="start" font-size="{size}" font-weight="bold" fill="#38516d">{}</text>"##,
                b.x,
                b.y,
                b.width,
                b.height,
                b.y + cfg.heading_baseline,
                Label(&text)
            )?;
        }
        // Contacts and rounded bends can use the clear strip around the card.
        Svg::new(
            layout,
            &self.styles,
            |i| diagram.nodes[i].id,
            |i| diagram.groups[i].id,
        )
        .routes(&mut out, |b| Rect {
            x: b.x + cfg.route_inset,
            y: b.y + cfg.route_inset,
            width: b.width - 2. * cfg.route_inset,
            height: b.height - 2. * cfg.route_inset,
        })?;
        for n in &layout.nodes {
            self.cards[n.id].draw(&mut out, n.bounds, cfg)?;
        }
        labels(&mut out, layout, |out, l| {
            let config = TextConfig::edge_label();
            let caption = &self.captions[l.edge];
            let (x, anchor) =
                crate::render::svg::caption_anchor(l, config.padding_x, caption.width);
            writeln!(out, r#"<g text-anchor="{anchor}">"#)?;
            caption.draw(out, x, l.bounds.y + config.padding_y)?;
            out.push_str("</g>\n");
            Ok(())
        })?;
        out.push_str("</g>\n</svg>\n");
        Ok(out.into_bytes())
    }
}

// Select a clear run in the header, accounting for routes entering the frame.
fn heading_space(layout: &LayoutResult, b: Rect, width: f64, cfg: &Config) -> (f64, f64) {
    let mut busy = vec![];
    for edge in &layout.edges {
        for p in edge.points.windows(2) {
            let (a, c) = (p[0], p[1]);
            if a.y.min(c.y) < b.y + cfg.heading_height && a.y.max(c.y) > b.y {
                let left = a.x.min(c.x) - cfg.route_clearance;
                let right = a.x.max(c.x) + cfg.route_clearance;
                if left < b.right() && right > b.x {
                    busy.push((left, right))
                }
            }
        }
    }
    busy.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut x = b.x + cfg.heading_margin;
    let mut best = (x, 0.);
    busy.push((b.right() - cfg.heading_margin, b.right()));
    for (start, end) in busy {
        if start - x >= width {
            return (x, start - x);
        }
        if start - x > best.1 {
            best = (x, start - x)
        }
        x = x.max(end);
    }
    if best.1 > 0. {
        best
    } else {
        (b.x + cfg.heading_margin, b.width - 2. * cfg.heading_margin)
    }
}
