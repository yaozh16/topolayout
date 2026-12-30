//! Resolve v1 dimensions and per-field overrides before building the graph.
use super::{
    Group, Label, LabelText, Node, NodeDefaults, Proxy, Request, TextDefaults, style::Content,
};
use crate::layout::content::MemberText;
use crate::{Dimension, EdgeLabel, LayoutError, Size, TextConfig, TextLayout};
use serde::Deserialize;

#[derive(Clone, Copy, Deserialize)]
#[serde(untagged)]
pub(super) enum Length {
    Fixed(f64),
    Auto(Automatic),
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Automatic {
    Auto,
}

impl From<Length> for Dimension {
    fn from(value: Length) -> Self {
        match value {
            Length::Fixed(n) => Self::Fixed(n),
            Length::Auto(_) => Self::Auto,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Metrics {
    font_size: Option<f64>,
    line_height: Option<f64>,
    padding_x: Option<f64>,
    padding_y: Option<f64>,
    baseline_em: Option<f64>,
}

impl Metrics {
    fn apply(&self, config: &mut TextConfig) {
        config.font_size = self.font_size.unwrap_or(config.font_size);
        config.line_height = self.line_height.unwrap_or(config.line_height);
        config.padding_x = self.padding_x.unwrap_or(config.padding_x);
        config.padding_y = self.padding_y.unwrap_or(config.padding_y);
        config.baseline_em = self.baseline_em.unwrap_or(config.baseline_em);
    }
}

// Merge fields independently. Only implicit line heights follow the final font size.
fn resolve<'a>(
    mut config: TextConfig,
    font_size: Option<f64>,
    metrics: impl Iterator<Item = &'a Metrics>,
) -> TextConfig {
    let leading = config.line_height - config.font_size;
    config.font_size = font_size.unwrap_or(config.font_size);
    let mut explicit = false;
    for m in metrics {
        m.apply(&mut config);
        explicit |= m.line_height.is_some();
    }
    if !explicit {
        config.line_height = config.font_size + leading;
    }
    config
}

impl Group {
    pub(super) fn measure(
        &self,
        font: Option<f64>,
        defaults: &TextDefaults,
    ) -> Result<TextLayout, LayoutError> {
        let config = resolve(
            TextConfig::group(),
            font,
            defaults
                .text_layout
                .iter()
                .chain(self.text_layout.as_deref()),
        );
        TextLayout::measure(self.text.as_deref().unwrap_or(&self.id), &config)
    }
}

impl Node {
    pub(super) fn measure(
        &mut self,
        font: Option<f64>,
        defaults: &NodeDefaults,
        style: &Content,
    ) -> Result<Size, LayoutError> {
        let mut config = resolve(
            TextConfig::node(),
            font,
            defaults
                .text_layout
                .as_deref()
                .into_iter()
                .chain(self.text_layout.as_deref()),
        );
        config.width = self
            .width
            .or(defaults.width)
            .map_or(Dimension::Auto, Into::into);
        config.height = self
            .height
            .or(defaults.height)
            .map_or(Dimension::Auto, Into::into);
        let text = self.text.as_deref().unwrap_or(&self.id);
        if let (Dimension::Fixed(width), Dimension::Fixed(height)) = (config.width, config.height)
            && font.is_none()
            && defaults.text_layout.is_none()
            && self.text_layout.is_none()
            && !text.contains('\n')
        {
            return Ok(Size { width, height });
        }
        let layout = style.config.measure(&MemberText {
            text,
            config,
            horizontal_icon: style.icon(&self.id),
        })?;
        let size = layout.size;
        self.layout = Some(Box::new(layout));
        Ok(size)
    }
}

impl Request {
    pub(super) fn proxy(
        &self,
        id: &str,
        text: &str,
        width: Option<Length>,
        height: Option<Length>,
        metrics: Option<&Metrics>,
        show_members: bool,
    ) -> Result<Proxy, LayoutError> {
        let mut config = resolve(
            TextConfig::node(),
            self.font_size,
            self.proxy_defaults.text_layout.iter().chain(metrics),
        );
        config.width = width.map_or(Dimension::Auto, Into::into);
        config.height = height.map_or(Dimension::Auto, Into::into);
        let layout = self.style.config.measure(&MemberText {
            text,
            config,
            horizontal_icon: self.style.icon(id),
        })?;
        Ok(Proxy {
            text: text.into(),
            layout,
            members: None,
            show_members,
        })
    }
}

impl Proxy {
    pub(super) fn measure_members(
        &mut self,
        request: &Request,
        ids: &[usize],
    ) -> Result<Size, LayoutError> {
        if !self.show_members || ids.is_empty() {
            return Ok(self.layout.size);
        }
        let mut items: Vec<_> = ids
            .iter()
            .map(|&id| {
                let node = &request.nodes[id];
                let metrics = request
                    .node_defaults
                    .text_layout
                    .as_deref()
                    .into_iter()
                    .chain(&request.member_defaults.text_layout)
                    .chain(node.text_layout.as_deref());
                MemberText {
                    text: node.text.as_deref().unwrap_or(&node.id),
                    config: resolve(TextConfig::node(), request.font_size, metrics),
                    horizontal_icon: request.style.icon(&node.id),
                }
            })
            .collect();
        let config = &request.style.config;
        // A fixed thumbnail scales the natural grid as a unit. Only an
        // automatic height can grow to accommodate additional wrapped lines.
        let available = match self.layout.config.height {
            Dimension::Auto => self.layout.config.width,
            Dimension::Fixed(_) => Dimension::Auto,
        };
        let members = config.members(&mut items, available)?;
        let size = config.proxy_size(&self.layout, &members.layout);
        self.members = Some(members);
        Ok(size)
    }
}

impl Label {
    pub(super) fn build(
        &mut self,
        font: Option<f64>,
        defaults: &TextDefaults,
    ) -> Result<EdgeLabel, LayoutError> {
        let lines = match &self.text {
            LabelText::Line(line) => std::slice::from_ref(line),
            LabelText::Lines(lines) => lines.as_slice(),
        };
        let mut label = EdgeLabel::new(lines);
        if font.is_none()
            && defaults.text_layout.is_none()
            && self.text_layout.is_none()
            && !matches!(self.width, Some(Length::Auto(_)))
            && !matches!(self.height, Some(Length::Auto(_)))
        {
            if let Some(Length::Fixed(w)) = self.width {
                label.size.width = w;
            }
            if let Some(Length::Fixed(h)) = self.height {
                label.size.height = h;
            }
            return Ok(label);
        }
        if label.text.is_empty() {
            return Ok(label);
        }
        let mut config = resolve(
            TextConfig::edge_label(),
            font,
            defaults
                .text_layout
                .iter()
                .chain(self.text_layout.as_deref()),
        );
        config.width = self.width.map_or(Dimension::Auto, Into::into);
        // Omitted height keeps the original hard-line stack even with a fixed width.
        config.height = self.height.map_or_else(
            || Dimension::Fixed(config.natural_size(&label.text).height),
            Into::into,
        );
        let layout = TextLayout::measure(&label.text.join("\n"), &config)?;
        label.size = layout.size;
        self.layout = Some(Box::new(layout));
        Ok(label)
    }
}
