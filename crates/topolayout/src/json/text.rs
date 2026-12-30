//! Resolve v1 dimensions and per-field overrides before building the graph.
use super::{Group, GroupDefaults, Label, LabelText, Node, NodeDefaults, Proxy};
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

impl Group {
    pub(super) fn measure(&self, defaults: &GroupDefaults) -> Result<TextLayout, LayoutError> {
        let mut config = TextConfig::group();
        let mut explicit_height = false;
        for metrics in defaults
            .text_layout
            .iter()
            .chain(self.text_layout.as_deref())
        {
            metrics.apply(&mut config);
            explicit_height |= metrics.line_height.is_some();
        }
        // Keep the default leading when only the heading font changes.
        if !explicit_height {
            config.line_height += config.font_size - TextConfig::group().font_size;
        }
        TextLayout::measure(self.text.as_deref().unwrap_or(&self.id), &config)
    }
}

impl Node {
    pub(super) fn measure(&mut self, defaults: &NodeDefaults) -> Result<Size, LayoutError> {
        let config = node_config(
            self.width.or(defaults.width),
            self.height.or(defaults.height),
            defaults
                .text_layout
                .iter()
                .chain(&self.text_layout)
                .map(Box::as_ref),
        );
        let text = self.text.as_deref().unwrap_or(&self.id);
        if let (Dimension::Fixed(width), Dimension::Fixed(height)) = (config.width, config.height)
            && defaults.text_layout.is_none()
            && self.text_layout.is_none()
            && !text.contains('\n')
        {
            return Ok(Size { width, height });
        }
        let layout = TextLayout::measure(text, &config)?;
        let size = layout.size;
        self.layout = Some(Box::new(layout));
        Ok(size)
    }
}

// Original and replacement nodes use the same automatic dimensions and leading.
fn node_config<'a>(
    width: Option<Length>,
    height: Option<Length>,
    metrics: impl Iterator<Item = &'a Metrics>,
) -> TextConfig {
    let mut config = TextConfig {
        width: width.map_or(Dimension::Auto, Into::into),
        height: height.map_or(Dimension::Auto, Into::into),
        ..TextConfig::node()
    };
    let mut explicit_height = false;
    for metrics in metrics {
        metrics.apply(&mut config);
        explicit_height |= metrics.line_height.is_some();
    }
    if !explicit_height {
        config.line_height += config.font_size - TextConfig::node().font_size;
    }
    config
}

impl Proxy {
    pub(super) fn size(&self, show_members: bool) -> Size {
        let mut size = self.layout.size;
        // Automatic height reserves an equally tall band for the member thumbnail.
        if show_members && self.layout.config.height == Dimension::Auto {
            size.height *= 2.;
        }
        size
    }

    pub(super) fn measure(
        text: &str,
        width: Option<Length>,
        height: Option<Length>,
        metrics: Option<&Metrics>,
    ) -> Result<Self, LayoutError> {
        let config = node_config(width, height, metrics.into_iter());
        Ok(Self {
            text: text.into(),
            layout: TextLayout::measure(text, &config)?,
        })
    }
}

impl Label {
    pub(super) fn build(&mut self) -> Result<EdgeLabel, LayoutError> {
        let lines = match &self.text {
            LabelText::Line(line) => std::slice::from_ref(line),
            LabelText::Lines(lines) => lines.as_slice(),
        };
        let mut label = EdgeLabel::new(lines);
        if self.text_layout.is_none()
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
        let mut config = TextConfig::edge_label();
        if let Some(metrics) = &self.text_layout {
            metrics.apply(&mut config);
        }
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
