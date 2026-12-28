//! Extract common directed prefixes and suffixes, splitting at each branch.
use crate::*;
use std::collections::HashMap;

#[derive(Default)]
struct Branch {
    // Distances from a shared bend, and the edge reaching each endpoint.
    reaches: Vec<(f64, Point, EdgeId)>,
}
impl Branch {
    fn segments(&mut self, out: &mut Vec<BundleLayout>, mut start: Point, backward: bool) {
        if self.reaches.len() < 2 {
            return;
        }
        self.reaches.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut rest = &self.reaches[..];
        while rest.len() > 1 {
            let (d, end, _) = rest[0];
            let mut edges: Vec<_> = rest.iter().map(|&(_, _, id)| id).collect();
            edges.sort_unstable();
            let (a, b) = if backward { (end, start) } else { (start, end) };
            out.push(BundleLayout {
                start: a,
                end: b,
                edges,
            });
            start = end;
            rest = &rest[rest.partition_point(|r| r.0 == d)..];
        }
    }
}

pub(super) fn trunks(r: &LayoutResult, g: &Graph) -> Vec<BundleLayout> {
    let mut output = vec![];
    for backward in [false, true] {
        let mut lookup = HashMap::new();
        let mut branches: Vec<(Point, Branch)> = vec![];
        for e in &r.edges {
            if e.source == e.target || g.ports.contains_key(&e.id) {
                continue;
            }
            // A branch index can also be a node, group or region index.
            let mut parent = (false, if backward { e.target } else { e.source });
            for j in 1..e.points.len() {
                let i = if backward { e.points.len() - j } else { j };
                let (a, b) = if backward {
                    (e.points[i], e.points[i - 1])
                } else {
                    (e.points[i - 1], e.points[i])
                };
                let key = (
                    parent,
                    a.x.to_bits(),
                    a.y.to_bits(),
                    b.x > a.x,
                    b.y > a.y,
                    a.x == b.x,
                );
                let index = *lookup.entry(key).or_insert_with(|| {
                    branches.push((a, Branch::default()));
                    branches.len() - 1
                });
                let len = (a.x - b.x).abs() + (a.y - b.y).abs();
                branches[index].1.reaches.push((len, b, e.id));
                parent = (true, index);
            }
        }
        for (start, mut branch) in branches {
            branch.segments(&mut output, start, backward)
        }
    }
    output
}
