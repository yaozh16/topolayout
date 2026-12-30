//! Resolve style selectors before measuring icons and projecting visible items.
use super::{Collapse, Request};
use crate::{Gaps, GridGaps, layout::content::ContentConfig};
use serde::{Deserialize, Deserializer};
use std::collections::{BTreeMap, BTreeSet};

/// Select original node or group IDs, or input edge indices, explicitly or by class.
#[derive(Deserialize)]
#[serde(untagged)]
pub enum StyleSelector<T> {
    Ids(Vec<T>),
    Class { class: String },
}

impl<T> Default for StyleSelector<T> {
    fn default() -> Self {
        Self::Ids(Vec::new())
    }
}

impl<T> StyleSelector<T> {
    pub(super) fn resolve<'a>(&'a self, classes: &'a BTreeMap<String, Vec<T>>) -> &'a [T] {
        match self {
            Self::Ids(ids) => ids,
            Self::Class { class } => classes.get(class).map_or(&[], Vec::as_slice),
        }
    }
}

#[derive(Default)]
pub(super) struct Content {
    pub config: ContentConfig,
    icons: BTreeMap<String, (bool, bool)>,
    icon_rules: Vec<Rule>,
    pub nodes: BTreeMap<String, Vec<String>>,
    pub groups: BTreeMap<String, Vec<String>>,
    pub edges: BTreeMap<String, Vec<usize>>,
}
impl Content {
    pub fn icon(&self, name: &str) -> Option<bool> {
        self.icons
            .get(name)
            .and_then(|&(present, horizontal)| present.then_some(horizontal))
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Styles {
    Rules(Vec<Rule>),
    Other(serde::de::IgnoredAny),
}

#[derive(Deserialize)]
struct Rule {
    #[serde(default)]
    nodes: StyleSelector<String>,
    icon: Option<String>,
    icon_position: Option<String>,
    render: Option<Box<Settings>>,
}
#[derive(Deserialize)]
struct Settings {
    icon_size: Option<f64>,
    icon_gap: Option<f64>,
    member_spacing: Option<f64>,
    member_rank_spacing: Option<f64>,
    member_grid: Option<GridGaps>,
    member_header_ratio: Option<f64>,
    member_header_max: Option<f64>,
    member_width_ratio: Option<f64>,
    member_height_ratio: Option<f64>,
}
impl Settings {
    fn apply(self, config: &mut ContentConfig) {
        config.icon_size = self.icon_size.unwrap_or(config.icon_size);
        config.icon_gap = self.icon_gap.unwrap_or(config.icon_gap);
        config.member_header_ratio = self
            .member_header_ratio
            .unwrap_or(config.member_header_ratio);
        config.member_header_max = self.member_header_max.unwrap_or(config.member_header_max);
        config.member_width_ratio = self.member_width_ratio.unwrap_or(config.member_width_ratio);
        config.member_height_ratio = self
            .member_height_ratio
            .unwrap_or(config.member_height_ratio);
        let grid = self.member_grid.unwrap_or_default();
        if let Some(dx) = grid
            .column_gaps
            .or_else(|| self.member_spacing.map(Gaps::Uniform))
        {
            config.member_grid.column_gaps = Some(dx);
        }
        if let Some(dy) = grid
            .row_gaps
            .or_else(|| self.member_rank_spacing.map(Gaps::Uniform))
        {
            config.member_grid.row_gaps = Some(dy);
        }
    }
}
impl<'de> Deserialize<'de> for Content {
    fn deserialize<D: Deserializer<'de>>(data: D) -> Result<Self, D::Error> {
        let mut content = Self::default();
        if let Styles::Rules(rules) = Styles::deserialize(data)? {
            for mut rule in rules {
                if let Some(settings) = rule.render.take() {
                    settings.apply(&mut content.config);
                }
                if rule.icon.is_some() || rule.icon_position.is_some() {
                    content.icon_rules.push(rule);
                }
            }
        }
        Ok(content)
    }
}

impl Request {
    pub(super) fn resolve_styles(&mut self) {
        let style = &mut self.style;
        // Preserve original IDs so both selector forms use the same projection.
        for (id, edge) in self.edges.iter().enumerate() {
            if let Some(class) = &edge.class {
                style.edges.entry(class.clone()).or_default().push(id);
            }
        }
        for node in &self.nodes {
            if let Some(class) = &node.class {
                style
                    .nodes
                    .entry(class.clone())
                    .or_default()
                    .push(node.id.clone());
            }
        }
        // A collapsed group keeps its class but is drawn as a node.
        let mut collapsed = BTreeSet::new();
        if let Some(view) = &self.view {
            for item in &view.collapsed_groups {
                collapsed.insert(match item {
                    Collapse::Name(id) => id,
                    Collapse::Object(group) => &group.id,
                });
            }
            for item in &view.aggregates {
                if let Some(class) = &item.class {
                    style
                        .nodes
                        .entry(class.clone())
                        .or_default()
                        .push(item.id.clone());
                }
            }
        }
        for group in &self.groups {
            if let Some(class) = &group.class {
                let classes = if collapsed.contains(&group.id) {
                    &mut style.nodes
                } else {
                    &mut style.groups
                };
                classes
                    .entry(class.clone())
                    .or_default()
                    .push(group.id.clone());
            }
        }
        // Replay in declaration order so class and ID rules can each set one property.
        for rule in std::mem::take(&mut style.icon_rules) {
            for id in rule.nodes.resolve(&style.nodes) {
                let (enabled, horizontal) = style.icons.entry(id.clone()).or_insert((false, true));
                *enabled |= rule.icon.is_some();
                if let Some(pos) = &rule.icon_position {
                    *horizontal = matches!(pos.as_str(), "left" | "right");
                }
            }
        }
    }
}
