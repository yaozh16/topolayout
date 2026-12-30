//! Sibling arrangements in drawing coordinates with item references and empty space.
use super::{Constraint, Graph, LayoutError, Rule};
use std::sync::Arc;

/// One gap for the whole axis or one value per track boundary.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Deserialize), serde(untagged))]
pub enum Gaps {
    Uniform(f64),
    Each(Vec<f64>),
}
impl Gaps {
    pub(crate) fn at(&self, index: usize, fallback: f64) -> f64 {
        match self {
            Self::Uniform(n) => *n,
            Self::Each(v) => v.get(index).copied().unwrap_or(fallback),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(
    feature = "json",
    derive(serde::Deserialize),
    serde(rename_all = "lowercase")
)]
pub enum Align {
    Start,
    #[default]
    Center,
    End,
}

/// Placement within a grid cell or the cross axis of a flex row or column.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Deserialize), serde(default))]
pub struct Cell {
    pub align_x: Align,
    pub align_y: Align,
    pub stretch_x: bool,
    pub stretch_y: bool,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "json", derive(serde::Deserialize), serde(tag = "type"))]
pub enum Member {
    /// Reserve a slot without adding a graph vertex or routing obstacle.
    #[cfg_attr(feature = "json", serde(rename = "spacer"))]
    Spacer {
        #[cfg_attr(feature = "json", serde(default))]
        width: f64,
        #[cfg_attr(feature = "json", serde(default))]
        height: f64,
    },
    #[cfg_attr(feature = "json", serde(untagged))]
    Name(String),
    #[cfg_attr(feature = "json", serde(untagged))]
    Item {
        id: String,
        #[cfg_attr(feature = "json", serde(flatten))]
        cell: Cell,
    },
    #[cfg_attr(feature = "json", serde(untagged))]
    Layout(Arrangement),
}
impl From<&str> for Member {
    fn from(id: &str) -> Self {
        Self::Name(id.into())
    }
}
impl From<Arrangement> for Member {
    fn from(value: Arrangement) -> Self {
        Self::Layout(value)
    }
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "json", derive(serde::Deserialize), serde(tag = "type"))]
pub enum Arrangement {
    #[cfg_attr(feature = "json", serde(rename = "flex_LR"))]
    FlexLR {
        members: Vec<Member>,
        gap: Option<f64>,
        #[cfg_attr(feature = "json", serde(flatten))]
        cell: Cell,
    },
    #[cfg_attr(feature = "json", serde(rename = "flex_TB"))]
    FlexTB {
        members: Vec<Member>,
        gap: Option<f64>,
        #[cfg_attr(feature = "json", serde(flatten))]
        cell: Cell,
    },
    #[cfg_attr(feature = "json", serde(rename = "grid"))]
    Grid {
        rows: Vec<Vec<Member>>,
        column_gaps: Option<Gaps>,
        row_gaps: Option<Gaps>,
        #[cfg_attr(feature = "json", serde(flatten))]
        cell: Cell,
    },
}
impl Arrangement {
    /// Place items in one row, using the graph's horizontal spacing.
    pub fn flex_lr(members: Vec<Member>) -> Self {
        Self::FlexLR {
            members,
            gap: None,
            cell: Cell::default(),
        }
    }

    /// Place items in one column, using the graph's vertical spacing.
    pub fn flex_tb(members: Vec<Member>) -> Self {
        Self::FlexTB {
            members,
            gap: None,
            cell: Cell::default(),
        }
    }

    /// Share column widths and row heights across sibling items.
    pub fn grid(rows: Vec<Vec<Member>>) -> Self {
        Self::Grid {
            rows,
            column_gaps: None,
            row_gaps: None,
            cell: Cell::default(),
        }
    }

    fn collect(&self, graph: &Graph, items: &mut Vec<usize>) -> Result<(), LayoutError> {
        let rows = match self {
            Self::Grid { rows, .. } => rows.as_slice(),
            Self::FlexLR { members, .. } | Self::FlexTB { members, .. } => {
                std::slice::from_ref(members)
            }
        };
        for member in rows.iter().flatten() {
            match member {
                Member::Spacer { .. } => {}
                Member::Name(id) | Member::Item { id, .. } => items.push(graph.item_id(id)?),
                Member::Layout(layout) => layout.collect(graph, items)?,
            }
        }
        Ok(())
    }
}
impl Graph {
    /// Arrange siblings as a block. Pins and alignments still refer to the original items.
    pub fn arrange(&mut self, arrangement: Arrangement) -> Result<(), LayoutError> {
        let mut items = Vec::new();
        arrangement.collect(self, &mut items)?;
        if !items.is_empty() {
            // Only graph references consume projection slots.
            let slots = (0..items.len()).collect();
            self.rules.push(Rule {
                kind: Constraint::Arrange(Arc::new(arrangement), slots),
                items,
            });
        }
        Ok(())
    }
}

/// Optional per-axis spacing for grids.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Deserialize))]
pub struct GridGaps {
    pub column_gaps: Option<Gaps>,
    pub row_gaps: Option<Gaps>,
}
