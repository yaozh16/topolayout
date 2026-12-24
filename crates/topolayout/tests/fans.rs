//! Regression cases spanning the old 128-turn cutoff.
use topolayout::*;

fn reciprocal_fan(n: usize) -> Graph {
    let mut g = Graph::new();
    for i in 0..n + 2 {
        g.add_node(i.to_string(), 96., 40.).unwrap();
    }
    for i in 2..n + 2 {
        for (a, b) in [(0, i), (1, i), (i, 1)] {
            g.add_edge_by_id(a, b).unwrap();
        }
    }
    g
}

fn crossings(r: &LayoutResult) -> usize {
    let mut h = vec![];
    let mut v = vec![];
    for e in &r.edges {
        for p in e.points.windows(2) {
            let (a, b) = (p[0], p[1]);
            if a.x == b.x {
                v.push((a.x, a.y.min(b.y), a.y.max(b.y), e.id))
            } else {
                assert_eq!(a.y, b.y);
                h.push((a.y, a.x.min(b.x), a.x.max(b.x), e.id))
            }
        }
    }
    h.iter()
        .map(|&(y, l, r, id)| {
            v.iter()
                .filter(|&&(x, t, b, i)| i != id && l < x && x < r && t < y && y < b)
                .count()
        })
        .sum()
}

#[test]
fn reciprocal_hub_does_not_split_peers() {
    for mode in [Bundling::Auto, Bundling::Off] {
        let mut previous = 0;
        for n in [42, 43, 44, 45, 64, 128] {
            let g = reciprocal_fan(n);
            let r = g
                .layout_with(&LayoutOptions::default().bundling(mode))
                .unwrap();
            assert_eq!(r.edges.len(), n * 3);
            let hits = crossings(&r);
            if n == 44 {
                assert!(hits <= 1260 && hits <= previous + 420)
            }
            previous = hits;
            assert_eq!(
                r.edges[0].points[0] == r.edges[3].points[0],
                mode == Bundling::Auto
            );
            for row in r.edges.chunks(3) {
                assert_ne!(row[1].points.first(), row[2].points.last());
                assert_ne!(row[1].points.last(), row[2].points.first());
            }
        }
    }
}

#[test]
fn incoming_and_outgoing_trunks_keep_individual_branches() {
    for reverse in [false, true] {
        let mut g = Graph::new();
        for i in 0..=8 {
            g.add_node(i.to_string(), 72., 32.).unwrap();
        }
        for i in 1..=8 {
            let (a, b) = if reverse { (i, 0) } else { (0, i) };
            g.add_edge_by_id(a, b).unwrap();
        }
        for dir in [
            Direction::LeftToRight,
            Direction::BottomToTop,
            Direction::TopToBottom,
            Direction::RightToLeft,
        ] {
            let opt = LayoutOptions::default().direction(dir);
            let r = g.layout_with(&opt).unwrap();
            let contact = |e: &EdgeLayout| {
                if reverse {
                    *e.points.last().unwrap()
                } else {
                    e.points[0]
                }
            };
            assert!(r.edges.iter().all(|e| contact(e) == contact(&r.edges[0])));
            assert!(r.edges.windows(2).all(|p| p[0].points != p[1].points));
        }
    }
}

#[test]
fn terminal_fork_has_a_common_stem() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    for key in ["A", "B", "C"] {
        g.add_node(key, 96., 40.)?;
    }
    g.add_edge("A", "B")?;
    g.add_edge("A", "C")?;
    let r = g.layout()?;
    assert_eq!(r.edges[0].points[..2], r.edges[1].points[..2]);
    Ok(())
}
