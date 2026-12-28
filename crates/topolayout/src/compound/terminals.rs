//! Arrange independent terminals in aligned groups.
use super::*;
use std::collections::BTreeMap;

impl Tree {
    // Independent terminals fan out across the axis of the aligned groups.
    pub(super) fn terminal_direction(&self, group: usize, flow: Direction) -> Direction {
        let scope = &self.scopes[group - self.n];
        if group == self.root || !scope.graph.edges.is_empty() || !scope.graph.rules.is_empty() {
            return flow;
        }
        let parent = &self.scopes[self.parent[group] - self.n].graph;
        for rule in &parent.rules {
            if let Constraint::Align(axis) = rule.kind
                && rule.items.len() > 1
                && rule.items.contains(&self.local[group])
            {
                return match axis {
                    Axis::X => Direction::TopToBottom,
                    Axis::Y => Direction::LeftToRight,
                };
            }
        }
        flow
    }
}

impl Scope {
    // Pack independent members in parallel columns, one per affinity. This
    // keeps shared members adjacent without introducing synthetic edges.
    pub(super) fn pack_members(&mut self, opt: &LayoutOptions) {
        let keys = &self.graph.affinity;
        if !self.graph.edges.is_empty()
            || !self.graph.rules.is_empty()
            || keys.is_empty()
            || keys.contains(&usize::MAX)
        {
            return;
        }
        let mut columns = BTreeMap::<usize, Vec<usize>>::new();
        for (id, &key) in keys.iter().enumerate() {
            columns.entry(key).or_default().push(id);
        }
        if columns.len() < 2 {
            return;
        }
        let sideways = matches!(
            opt.direction,
            Direction::LeftToRight | Direction::RightToLeft
        );
        let d = &mut self.drawing;
        let mut offset = 0.;
        let mut depth = 0_f64;
        for ids in columns.values() {
            let mut span = 0_f64;
            let mut pos = 0.;
            for &id in ids {
                let r = &mut d.nodes[id].bounds;
                let (w, h) = if sideways {
                    (r.x, r.y) = (pos, offset);
                    (r.height, r.width)
                } else {
                    (r.x, r.y) = (offset, pos);
                    (r.width, r.height)
                };
                pos += h + opt.node_spacing;
                span = span.max(w);
            }
            depth = depth.max(pos - opt.node_spacing);
            offset += span + opt.node_spacing;
        }
        let width = offset - opt.node_spacing;
        (d.width, d.height) = if sideways {
            (depth, width)
        } else {
            (width, depth)
        };
    }
}
