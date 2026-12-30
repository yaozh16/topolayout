//! Measure nested sibling layouts, then place their bounding boxes as ordinary vertices.
use super::tracks::Tracks;
use crate::*;

struct Child {
    col: usize,
    row: usize,
    cell: Cell,
    size: Size,
    content: Content,
}

enum Content {
    Item(usize),
    Block(Tracks, Vec<Child>),
}

impl Child {
    fn place(self, frame: Rect, nodes: &mut [NodeLayout]) {
        match self.content {
            Content::Item(id) => nodes[id].bounds = frame,
            Content::Block(mut tracks, children) => {
                tracks.expand(
                    frame.width - self.size.width,
                    frame.height - self.size.height,
                );
                for child in children {
                    let mut bounds = tracks.cell(child.col, child.row, child.size, child.cell);
                    bounds.x += frame.x;
                    bounds.y += frame.y;
                    child.place(bounds, nodes);
                }
            }
        }
    }
}

struct Measure<'a> {
    graph: &'a Graph,
    options: &'a LayoutOptions,
    // Each edge belongs to the first container where its endpoints separate.
    labels: Vec<Vec<(usize, Size)>>,
    positions: Vec<Option<(usize, usize)>>,
}

impl Measure<'_> {
    fn block(
        &mut self,
        tree: &Arrangement,
        leaves: &mut impl Iterator<Item = Option<usize>>,
        ids: &mut Vec<usize>,
    ) -> Option<Child> {
        let (rows, cell, horizontal, vertical, columns, lines, gap) = match tree {
            Arrangement::Grid {
                rows,
                cell,
                column_gaps,
                row_gaps,
            } => (
                rows.as_slice(),
                *cell,
                false,
                false,
                column_gaps.as_ref(),
                row_gaps.as_ref(),
                None,
            ),
            Arrangement::FlexLR { members, cell, gap } => (
                std::slice::from_ref(members),
                *cell,
                true,
                false,
                None,
                None,
                *gap,
            ),
            Arrangement::FlexTB { members, cell, gap } => (
                std::slice::from_ref(members),
                *cell,
                false,
                true,
                None,
                None,
                *gap,
            ),
        };
        let start = ids.len();
        let mut children = vec![];
        let mut ends = vec![];
        let mut tracks = Tracks::default();
        let mut slots = 0;
        for (y, row) in rows.iter().enumerate() {
            for (x, member) in row.iter().enumerate() {
                let (col, row) = if horizontal {
                    (slots, 0)
                } else if vertical {
                    (0, slots)
                } else {
                    (x, y)
                };
                let mut child = match member {
                    // A spacer contributes to track sizes and gaps, but has
                    // no endpoint or rectangle to place in the visible graph.
                    Member::Spacer { width, height } => {
                        tracks.add(
                            col,
                            row,
                            Size {
                                width: *width,
                                height: *height,
                            },
                        );
                        slots += 1;
                        continue;
                    }
                    Member::Layout(nested) => {
                        let Some(block) = self.block(nested, leaves, ids) else {
                            continue;
                        };
                        block
                    }
                    Member::Name(_) | Member::Item { .. } => {
                        let Some(id) = leaves.next().flatten() else {
                            continue;
                        };
                        ids.push(id);
                        let cell = match member {
                            Member::Item { cell, .. } => *cell,
                            _ => Cell::default(),
                        };
                        Child {
                            col: 0,
                            row: 0,
                            size: self.graph.sizes[id],
                            content: Content::Item(id),
                            cell,
                        }
                    }
                };
                (child.col, child.row) = (col, row);
                tracks.add(col, row, child.size);
                slots += 1;
                children.push(child);
                ends.push(ids.len());
            }
        }
        if slots == 0 {
            return None;
        }
        let mut first = start;
        for (child, end) in children.iter().zip(ends) {
            for &id in &ids[first..end] {
                self.positions[id] = Some((child.col, child.row));
            }
            first = end;
        }
        for &id in &ids[start..] {
            let (x, y) = self.positions[id].unwrap();
            for &(other, label) in &self.labels[id] {
                let Some((u, v)) = self.positions[other] else {
                    continue;
                };
                if y == v && x != u {
                    tracks.reserve(true, x, u, self.options.label_span(label, true));
                } else if x == u && y != v {
                    tracks.reserve(false, y, v, self.options.label_span(label, false));
                }
            }
        }
        for &id in &ids[start..] {
            self.positions[id] = None;
        }
        let size = tracks.place(
            columns,
            lines,
            gap.unwrap_or(self.options.node_spacing),
            gap.unwrap_or(self.options.rank_spacing),
        );
        Some(Child {
            col: 0,
            row: 0,
            cell,
            size,
            content: Content::Block(tracks, children),
        })
    }
}

pub(super) fn place(
    g: &Graph,
    opt: &LayoutOptions,
    custom: Option<&dyn LayoutAlgorithm>,
    nodes: &mut [NodeLayout],
) -> Result<Size, LayoutError> {
    let mut measure = Measure {
        graph: g,
        options: opt,
        labels: vec![vec![]; nodes.len()],
        positions: vec![None; nodes.len()],
    };
    for (&id, label) in &g.labels {
        let (a, b) = g.edges[id];
        measure.labels[a].push((b, label.size));
    }
    let mut owner = vec![usize::MAX; nodes.len()];
    let mut blocks = Graph::new();
    for rule in &g.rules {
        if let Constraint::Arrange(tree, slots) = &rule.kind {
            let mut visible = slots.iter().zip(&rule.items).peekable();
            let mut leaves =
                (0..).map(|i| visible.next_if(|&(&slot, _)| slot == i).map(|(_, &id)| id));
            let mut ids = Vec::new();
            if let Some(block) = measure.block(tree, &mut leaves, &mut ids) {
                for id in ids {
                    owner[id] = blocks.sizes.len();
                }
                let size = block.size;
                block.place(
                    Rect {
                        width: size.width,
                        height: size.height,
                        ..Rect::default()
                    },
                    nodes,
                );
                blocks.sizes.push(size);
            }
        }
    }
    for (i, block) in owner.iter_mut().enumerate() {
        if *block == usize::MAX {
            *block = blocks.sizes.len();
            blocks.sizes.push(g.sizes[i]);
        }
    }
    for (id, &(a, b)) in g.edges.iter().enumerate() {
        if owner[a] != owner[b] {
            let edge = blocks.push_edge(owner[a], owner[b]);
            if let Some(label) = g.labels.get(&id) {
                blocks.labels.insert(edge, label.clone());
            }
        }
    }
    let mut initial = if blocks.sizes.len() == 1 && custom.is_none() {
        super::empty(&blocks, opt)
    } else {
        super::solve(&blocks, opt, custom)?
    };
    super::constraints::apply(&mut initial.nodes, &g.rules, opt, Some((&owner, nodes)))?;
    // A trailing spacer can extend beyond every visible node.
    let mut extent = Size::default();
    for block in &initial.nodes {
        extent.width = extent.width.max(block.bounds.right());
        extent.height = extent.height.max(block.bounds.bottom());
    }
    for node in nodes {
        let frame = initial.nodes[owner[node.id]].bounds;
        node.bounds.x += frame.x;
        node.bounds.y += frame.y;
    }
    Ok(extent)
}
