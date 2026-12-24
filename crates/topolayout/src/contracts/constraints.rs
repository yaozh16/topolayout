//! Drawing-space constraints on sibling items and contacts on node faces.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Algorithm {
    #[default]
    Layered,
    /// Row-major insertion order, with the given maximum number of columns.
    Grid { columns: usize },
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    Top,
    Bottom,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Port {
    pub side: Side,
    /// Fraction from left to right or top to bottom, inclusive.
    pub offset: f64,
}
impl Port {
    pub fn point(self, b: Rect) -> Point {
        let rect_x = b.x + self.offset * b.width;
        let rect_y = b.y + self.offset * b.height;
        match self.side {
            Side::Left => Point { x: b.x, y: rect_y },
            Side::Right => Point {
                x: b.right(),
                y: rect_y,
            },
            Side::Top => Point { x: rect_x, y: b.y },
            Side::Bottom => Point {
                x: rect_x,
                y: b.bottom(),
            },
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum Constraint {
    Pin(Point),
    Align(Axis),
    Order(Axis),
    EqualSize,
}
#[derive(Clone, Debug)]
pub(crate) struct Rule {
    pub kind: Constraint,
    pub items: Vec<usize>,
}

impl LayoutOptions {
    pub fn algorithm(mut self, algorithm: Algorithm) -> Self {
        self.algorithm = algorithm;
        self
    }
}
impl Graph {
    fn constrain(&mut self, kind: Constraint, names: &[&str]) -> Result<(), LayoutError> {
        // Group indices count backwards to stay stable as nodes are appended.
        let items = names
            .iter()
            .map(|s| {
                if matches!(kind, Constraint::EqualSize) {
                    return self
                        .group_id(s)
                        .map(|i| !i)
                        .ok_or_else(|| LayoutError::UnknownGroup((*s).into()));
                }
                self.node_id(s)
                    .or_else(|| self.group_id(s).map(|i| !i))
                    .ok_or_else(|| LayoutError::UnknownNode((*s).into()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if !items.is_empty() {
            self.rules.push(Rule { kind, items })
        }
        Ok(())
    }
    /// Fix the top left in the containing scope's content coordinates.
    pub fn pin(&mut self, name: &str, x: f64, y: f64) -> Result<(), LayoutError> {
        if ![x, y].iter().all(|v| v.is_finite() && *v >= 0.) {
            return Err(LayoutError::ConstraintConflict);
        }
        self.constrain(Constraint::Pin(Point { x, y }), &[name])
    }
    /// Match center coordinates along the given axis.
    pub fn align(&mut self, axis: Axis, names: &[&str]) -> Result<(), LayoutError> {
        self.constrain(Constraint::Align(axis), names)
    }
    /// Space siblings in increasing X or Y order.
    pub fn order(&mut self, axis: Axis, names: &[&str]) -> Result<(), LayoutError> {
        self.constrain(Constraint::Order(axis), names)
    }
    /// Give sibling groups the largest measured width and height in the set.
    /// Collapsed groups keep the size of their replacement node.
    pub fn equal_group_size(&mut self, names: &[&str]) -> Result<(), LayoutError> {
        self.constrain(Constraint::EqualSize, names)
    }
    /// None restores automatic contact selection on that end.
    pub fn set_ports(
        &mut self,
        id: EdgeId,
        from: Option<Port>,
        to: Option<Port>,
    ) -> Result<(), LayoutError> {
        if id >= self.edges.len() {
            return Err(LayoutError::UnknownEdge(id));
        }
        if [from, to]
            .into_iter()
            .flatten()
            .any(|p| !(0.0..=1.0).contains(&p.offset))
        {
            return Err(LayoutError::InvalidPort);
        }
        if from.is_none() && to.is_none() {
            self.ports.remove(&id);
        } else {
            self.ports.insert(id, [from, to]);
        }
        Ok(())
    }
}
