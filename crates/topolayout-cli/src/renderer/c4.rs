//! Draw C4 cards, boundaries and annotations on the shared routing geometry.
use super::{Label, icons::Icon, labels, routes, text::Block};
use crate::{
    Format,
    puml::{Diagram, Item},
};
use std::fmt::{self, Write};
use topolayout::{LayoutResult, Rect, Size, text_width};
use topolayout_json::Drawing;

// Keep a clear strip around each card for paths that skim node bounds.
const INSET: f64 = 14.;

struct Card {
    icon: Icon,
    body: Block,
    note: Block,
    size: Size,
}

impl Card {
    fn new(item: &Item) -> Self {
        let mut body = Block::default();
        let mut note = Block::default();
        let technology = if item.technology.is_empty() {
            item.kind.clone()
        } else {
            format!("{} · {}", item.kind, item.technology)
        };
        body.add(&item.name, 17., true, "currentColor", 250.);
        body.add(&technology, 13., false, "currentColor", 250.);
        if !item.description.is_empty() {
            body.height += 5.;
        }
        body.add(&item.description, 14., false, "#35495e", 250.);
        let mut size = body.padded(18., 16.);
        size.width = size.width.max(208.);
        let icon = Icon::for_kind(&item.kind);
        size.height += icon.extra_height();
        // Reserve room for a right-hand note without introducing a graph node.
        if !item.note.is_empty() {
            note.add(&item.note, 14., false, "#705726", 210.);
            size.width += note.width.ceil() + 38.;
            size.height = size.height.max(note.height + 24.);
        }
        size.width += 2. * INSET;
        size.height += 2. * INSET;
        Self {
            icon,
            body,
            note,
            size,
        }
    }

    fn draw(&self, out: &mut String, b: Rect) -> fmt::Result {
        let ink = self.icon.ink();
        writeln!(
            out,
            r#"<g transform="translate({} {})" color="{ink}">"#,
            b.x + INSET,
            b.y + INSET
        )?;
        let (mut w, h) = (b.width - 2. * INSET, b.height - 2. * INSET);
        if self.note.width > 0. {
            let nw = self.note.width.ceil() + 24.;
            w -= nw + 14.;
            let x = w + 14.;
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

struct Artwork {
    cards: Vec<Card>,
    captions: Vec<Block>,
    title: Block,
    legend: Block,
}

impl Artwork {
    fn new(diagram: &Diagram) -> Self {
        let mut title = Block::default();
        title.add(&diagram.title, 23., true, "#132d4a", 1000.);
        let mut legend = Block::default();
        legend.add(&diagram.legend, 14., false, "currentColor", 910.);
        let cards = diagram.nodes.iter().map(Card::new).collect();
        let captions = diagram
            .relations
            .iter()
            .map(|r| {
                let mut b = Block::default();
                b.add(&r.label, 14., false, "#243851", 198.);
                b.add(&r.technology, 12., false, "#526983", 198.);
                b
            })
            .collect();
        Self {
            cards,
            captions,
            title,
            legend,
        }
    }

    fn svg(&self, diagram: &Diagram, drawing: &Drawing<'_>) -> Result<Vec<u8>, fmt::Error> {
        let layout = drawing.geometry();
        let header = if self.title.height > 0. {
            self.title.height + 32.
        } else {
            0.
        };
        let footer = if self.legend.height > 0. {
            self.legend.height + 56.
        } else {
            0.
        };
        let w = layout
            .width
            .max(self.title.width)
            .max(self.legend.width + 40.)
            .ceil()
            + 72.;
        let h = (layout.height + header + footer).ceil() + 64.;
        let cx = w / 2.;
        let x = cx - layout.width / 2.;
        let y = header + 32.;
        let font = if diagram.style.font.is_empty() {
            "sans-serif".into()
        } else {
            format!(
                "{}, sans-serif",
                Label(&diagram.style.font)
                    .to_string()
                    .replace('"', "&quot;")
            )
        };
        let mut out = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" font-family="{font}" text-anchor="middle">
<title>{}</title>
<defs><marker id="arrow" markerWidth="9" markerHeight="9" refX="9" refY="4.5" markerUnits="userSpaceOnUse" orient="auto"><path d="M0 0L9 4.5L0 9Z" fill="#325877"/></marker></defs>
<rect width="100%" height="100%" fill="white"/>
"##,
            Label(&diagram.title)
        );
        self.title.draw(&mut out, cx, 28.)?;
        if footer > 0. {
            let style = &diagram.style;
            let lw = self.legend.width.ceil() + 40.;
            let lh = self.legend.height + 24.;
            let ly = h - lh - 30.;
            let color = if style.legend_text.is_empty() {
                "#334155"
            } else {
                &style.legend_text
            };
            let bg = if style.legend_fill.is_empty() {
                "#f1f5f9"
            } else {
                &style.legend_fill
            };
            let border = if style.legend_border.is_empty() {
                "#cbd5e1"
            } else {
                &style.legend_border
            };
            writeln!(
                out,
                r#"<g color="{color}"><rect x="{}" y="{ly}" width="{lw}" height="{lh}" rx="6" fill="{bg}" stroke="{border}"/>"#,
                cx - lw / 2.
            )?;
            self.legend.draw(&mut out, cx, ly + 12.)?;
            out.push_str("</g>\n");
        }
        writeln!(out, r#"<g transform="translate({x} {y})">"#)?;
        for g in &layout.groups {
            let item = &diagram.groups[g.id];
            let b = g.bounds;
            let kind = if item.description.is_empty() {
                &item.kind
            } else {
                &item.description
            };
            let text = format!("{} · {kind}", item.name);
            let em = text_width(&text, 1.08);
            let (left, space) = heading_space(layout, b, em * 14.);
            let size = 14_f64.min(space / em);
            writeln!(
                out,
                r##"<rect x="{}" y="{}" width="{}" height="{}" rx="14" fill="#e8f0fc" fill-opacity=".32" stroke="#7791ad" stroke-dasharray="7 4"/>
<text x="{left}" y="{}" text-anchor="start" font-size="{size}" font-weight="bold" fill="#38516d">{}</text>"##,
                b.x,
                b.y,
                b.width,
                b.height,
                b.y + 20.,
                Label(&text)
            )?;
        }
        // Contacts and rounded bends can use the clear strip around the card.
        routes(&mut out, drawing, |b| Rect {
            x: b.x + INSET,
            y: b.y + INSET,
            width: b.width - 2. * INSET,
            height: b.height - 2. * INSET,
        })?;
        for n in &layout.nodes {
            self.cards[n.id].draw(&mut out, n.bounds)?;
        }
        labels(&mut out, layout, |out, l| {
            let b = l.bounds;
            self.captions[l.edge].draw(out, b.x + b.width / 2., b.y + 4.)
        })?;
        out.push_str("</g>\n</svg>\n");
        Ok(out.into_bytes())
    }
}

// Select a clear run in the header, accounting for routes entering the frame.
fn heading_space(layout: &LayoutResult, b: Rect, width: f64) -> (f64, f64) {
    let mut busy = vec![];
    for edge in &layout.edges {
        for p in edge.points.windows(2) {
            let (a, c) = (p[0], p[1]);
            if a.y.min(c.y) < b.y + 26. && a.y.max(c.y) > b.y {
                let left = a.x.min(c.x) - 9.;
                let right = a.x.max(c.x) + 9.;
                if left < b.right() && right > b.x {
                    busy.push((left, right))
                }
            }
        }
    }
    busy.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut x = b.x + 12.;
    let mut best = (x, 0.);
    busy.push((b.right() - 12., b.right()));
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
        (b.x + 12., b.width - 24.)
    }
}

fn leader_length(layout: &LayoutResult) -> f64 {
    layout
        .edges
        .iter()
        .filter_map(|e| e.label.as_ref()?.leader())
        .map(|[a, b]| (a.x - b.x).hypot(a.y - b.y))
        .sum()
}

pub(crate) fn render(
    diagram: &Diagram,
    format: Format,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let art = Artwork::new(diagram);
    let sizes: Vec<_> = art.cards.iter().map(|card| card.size).collect();
    let captions: Vec<_> = art.captions.iter().map(Block::caption).collect();
    let request = diagram.request(&sizes, &captions, false)?;
    let drawing = request.layout()?;
    // Retry crowded diagrams with wider channels. Keep the smaller layout
    // when the extra space fails to shorten the callouts.
    let length = leader_length(drawing.geometry());
    if length > 16.
        && let Ok(larger) = diagram.request(&sizes, &captions, true)
        && let Ok(wide) = larger.layout()
        && leader_length(wide.geometry()) < length
    {
        return format.encode(&wide, || Ok(art.svg(diagram, &wide)?));
    }
    format.encode(&drawing, || Ok(art.svg(diagram, &drawing)?))
}
