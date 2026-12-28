//! Presentation data in graph insertion order. Parsing and alias resolution belong to the caller.

/// Card or boundary text.
pub struct Item<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub kind: &'a str,
    pub technology: &'a str,
    pub description: &'a str,
    pub note: &'a str,
}

pub struct Caption<'a> {
    pub label: &'a str,
    pub technology: &'a str,
}

#[derive(Default)]
pub struct Content<'a> {
    pub title: &'a str,
    pub legend: &'a str,
    pub font: &'a str,
    pub legend_text: &'a str,
    pub legend_fill: &'a str,
    pub legend_border: &'a str,
    pub nodes: Vec<Item<'a>>,
    pub groups: Vec<Item<'a>>,
    pub relations: Vec<Caption<'a>>,
}

/// C4 text sizes, line spacing and clearances in layout units.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub margin_x: f64,
    pub margin_y: f64,
    pub title_top: f64,
    pub title_gap: f64,
    pub legend_bottom: f64,
    pub legend_gap: f64,
    pub legend_padding_x: f64,
    pub legend_padding_y: f64,
    pub route_inset: f64,
    pub card_min_width: f64,
    pub card_text_width: f64,
    pub card_padding_x: f64,
    pub card_padding_y: f64,
    pub name_size: f64,
    pub kind_size: f64,
    pub body_size: f64,
    pub description_gap: f64,
    pub note_width: f64,
    pub note_padding: f64,
    pub note_gap: f64,
    pub caption_width: f64,
    pub technology_size: f64,
    pub title_width: f64,
    pub title_size: f64,
    pub legend_width: f64,
    pub line_gap: f64,
    pub paragraph_gap: f64,
    pub baseline_offset: f64,
    pub bold_factor: f64,
    pub heading_factor: f64,
    pub heading_baseline: f64,
    pub heading_height: f64,
    pub heading_margin: f64,
    pub route_clearance: f64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            margin_x: 36.,
            margin_y: 32.,
            title_top: 28.,
            title_gap: 32.,
            legend_bottom: 30.,
            legend_gap: 32.,
            legend_padding_x: 20.,
            legend_padding_y: 12.,
            route_inset: 14.,
            card_min_width: 208.,
            card_text_width: 250.,
            card_padding_x: 18.,
            card_padding_y: 16.,
            name_size: 17.,
            kind_size: 13.,
            body_size: 14.,
            description_gap: 5.,
            note_width: 210.,
            note_padding: 12.,
            note_gap: 14.,
            caption_width: 198.,
            technology_size: 12.,
            title_width: 1000.,
            title_size: 23.,
            legend_width: 910.,
            line_gap: 5.,
            paragraph_gap: 3.,
            baseline_offset: 1.,
            bold_factor: 1.06,
            heading_factor: 1.08,
            heading_baseline: 20.,
            heading_height: 26.,
            heading_margin: 12.,
            route_clearance: 9.,
        }
    }
}
