//! Behavioral checks for small multigraphs and seeded stress cases.
use topolayout::*;
const EPS: f64 = 1e-7;

fn contact(r: Rect, p: Point) -> bool {
    p.x >= r.x - EPS
        && p.x <= r.right() + EPS
        && p.y >= r.y - EPS
        && p.y <= r.bottom() + EPS
        && [
            (p.x - r.x),
            (p.x - r.right()),
            (p.y - r.y),
            (p.y - r.bottom()),
        ]
        .iter()
        .any(|d| d.abs() < EPS)
}
fn check(r: &LayoutResult) {
    for (i, n) in r.nodes.iter().enumerate() {
        assert_eq!(n.id, i);
        let b = n.bounds;
        assert!(
            b.x >= -EPS
                && b.y >= -EPS
                && b.right() <= r.width + EPS
                && b.bottom() <= r.height + EPS
        );
        assert!(r.nodes[..i].iter().all(|other| !b.overlaps(other.bounds)))
    }
    for (i, e) in r.edges.iter().enumerate() {
        assert_eq!(e.id, i);
        assert!(contact(r.nodes[e.source].bounds, e.points[0]));
        assert!(contact(r.nodes[e.target].bounds, *e.points.last().unwrap()));
        for p in &e.points {
            assert!(p.x >= -EPS && p.x <= r.width + EPS && p.y >= -EPS && p.y <= r.height + EPS)
        }
        for w in e.points.windows(2) {
            assert_ne!(w[0], w[1]);
            assert!(w[0].x == w[1].x || w[0].y == w[1].y);
            for n in &r.nodes {
                if n.id != e.source && n.id != e.target {
                    assert!(!n.bounds.crosses(w[0], w[1]), "{w:?} crosses {n:?}")
                }
            }
        }
    }
}
#[test]
fn small_multigraphs() {
    for line in include_str!("data/graphs.txt").lines() {
        let mut words = line.split_whitespace();
        let name = words.next().unwrap();
        let count: usize = words.next().unwrap().parse().unwrap();
        let mut g = Graph::new();
        for i in 0..count {
            let (w, h) = if name.starts_with("T15") {
                (64. + i as f64 * 23., 30. + (i % 3) as f64 * 22.)
            } else {
                (96., 40.)
            };
            g.add_node(i.to_string(), w, h).unwrap();
        }
        let mut expected = vec![];
        for edge in words {
            g.add_edge(&edge[..1], &edge[1..]).unwrap();
            let v = edge.parse::<usize>().unwrap();
            expected.push((v / 10, v % 10))
        }
        for dir in [
            Direction::TopToBottom,
            Direction::BottomToTop,
            Direction::LeftToRight,
            Direction::RightToLeft,
        ] {
            let opt = LayoutOptions::default().direction(dir);
            let r = g.layout_with(&opt).unwrap();
            assert_eq!(r, g.layout_with(&opt).unwrap());
            assert_eq!(r.nodes.len(), count);
            assert_eq!(
                r.edges
                    .iter()
                    .map(|e| (e.source, e.target))
                    .collect::<Vec<_>>(),
                expected
            );
            check(&r);
            for (i, e) in r.edges.iter().enumerate() {
                assert!(r.edges[..i].iter().all(|o| o.points != e.points))
            }
        }
    }
}
#[test]
fn stress() {
    for count in [10, 30, 50, 100, 200, 500, 1000] {
        let mut g = Graph::new();
        let mut seed = 23u32;
        for i in 0..count {
            let id = i.to_string();
            g.add_node(&id, 40. + (i % 3) as f64 * 9., 23.).unwrap();
            if i > 0 {
                for _ in 0..2 {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    let b = (seed % i).to_string();
                    g.add_edge(&b, &id).unwrap();
                }
                if i % 7 == 0 {
                    g.add_edge(&id, &(i / 3).to_string()).unwrap();
                }
            }
        }
        check(&g.layout().unwrap())
    }
}
#[test]
fn invalid_edits_leave_graph_usable() {
    let mut g = Graph::new();
    assert!(g.add_node("a", 1., f64::NAN).is_err());
    g.add_node("a", 20., 20.).unwrap();
    assert!(g.add_node("a", 20., 20.).is_err());
    assert!(g.add_edge("a", "b").is_err());
    assert_eq!(
        g.layout_with(&LayoutOptions::default().node_spacing(-1.)),
        Err(LayoutError::InvalidSpacing)
    );
    assert_eq!(g.layout().unwrap().nodes.len(), 1);
}
#[test]
fn directions_and_straight_lines() {
    let mut g = Graph::new();
    g.add_node("a", 120., 40.).unwrap();
    g.add_node("b", 50., 80.).unwrap();
    g.add_edge("a", "b").unwrap();
    let r = g
        .layout_with(
            &LayoutOptions::default()
                .direction(Direction::RightToLeft)
                .routing(Routing::Straight),
        )
        .unwrap();
    assert_eq!(r.nodes[0].bounds.width, 120.);
    assert_eq!(r.nodes[0].bounds.x - r.nodes[1].bounds.right(), 72.);
    assert_eq!(r.edges[0].points.len(), 2);
}

#[test]
fn split_and_join_preserves_a_straight_spine() {
    let mut g = Graph::new();
    for node in ["a", "b", "c", "d", "e"] {
        g.add_node(node, 96., 40.).unwrap();
    }
    for mid in ["b", "c", "d"] {
        g.add_edge("a", mid).unwrap();
        g.add_edge(mid, "e").unwrap();
    }
    let r = g.layout().unwrap();
    assert_eq!(r.nodes[0].bounds.x, r.nodes[2].bounds.x);
    assert_eq!(r.nodes[2].bounds.x, r.nodes[4].bounds.x);
    assert_eq!(r.edges[2].points.len(), 2);
    assert_eq!(r.edges[3].points.len(), 2);
    assert!(r.edges[0].points[0].x < r.edges[2].points[0].x);
    assert!(r.edges[2].points[0].x < r.edges[4].points[0].x);
}
#[test]
fn many_parallel_edges_and_loops_leave_separate_contacts() {
    let mut g = Graph::new();
    g.add_node("left", 48., 80.).unwrap();
    g.add_node("right", 90., 35.).unwrap();
    for _ in 0..200 {
        g.add_edge("left", "right").unwrap();
    }
    for _ in 0..4 {
        g.add_edge("left", "left").unwrap();
    }
    let r = g.layout().unwrap();
    check(&r);
    assert!(
        r.edges[..200]
            .windows(2)
            .all(|pair| pair[0].points[0].x < pair[1].points[0].x)
    )
}

#[test]
fn nested_and_gridded_graphs_keep_original_edges() {
    for seed in 1u32..=8 {
        let mut g = Graph::new();
        let mut rng = seed;
        let mut pick = |n| {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            (rng >> 12) % n
        };
        g.add_group("outer").unwrap();
        let groups = ["left", "middle", "right"];
        for group in groups {
            g.add_group(group).unwrap();
            g.set_parent(group, "outer").unwrap();
        }
        for i in 0..16 {
            let name = i.to_string();
            g.add_node(&name, 32.5 + pick(50) as f64, 20.25 + pick(32) as f64)
                .unwrap();
            if i < 12 {
                g.set_parent(&name, groups[i % groups.len()]).unwrap();
            }
        }
        for _ in 0..25 {
            g.add_edge(&pick(16).to_string(), &pick(16).to_string())
                .unwrap();
        }
        for dir in [
            Direction::TopToBottom,
            Direction::LeftToRight,
            Direction::RightToLeft,
            Direction::BottomToTop,
        ] {
            let opts = LayoutOptions::default().direction(dir);
            check(&g.layout_with(&opts).unwrap());
            check(
                &g.layout_with(&opts.algorithm(Algorithm::Grid { columns: 3 }))
                    .unwrap(),
            );
        }
    }
}

#[test]
fn outer_lane_stays_in_bounds_when_track_spacing_exceeds_node_spacing() {
    let mut g = Graph::new();
    for (i, (w, h)) in [
        (56., 36.),
        (40., 74.),
        (14., 76.),
        (125., 48.),
        (60., 92.),
        (35., 51.),
        (63., 85.),
        (57., 8.),
    ]
    .into_iter()
    .enumerate()
    {
        g.add_node(i.to_string(), w, h).unwrap();
    }
    for (a, b) in [
        (0, 1),
        (1, 2),
        (1, 3),
        (0, 4),
        (1, 5),
        (5, 6),
        (2, 7),
        (4, 6),
        (0, 7),
        (1, 4),
    ] {
        g.add_edge_by_id(a, b).unwrap();
    }
    let opts = LayoutOptions::default()
        .direction(Direction::RightToLeft)
        .edge_spacing(28.)
        .node_spacing(2.)
        .line_jump(LineJump::Arc);
    check(&g.layout_with(&opts).unwrap());
}

#[test]
fn text_layout_resolves_each_axis_and_keeps_hard_breaks() -> Result<(), LayoutError> {
    use Dimension::{Auto, Fixed};
    let measure = |width, height| {
        TextLayout::measure(
            "中文字符\r\n\nAA\n",
            &TextConfig {
                width,
                height,
                font_size: 10.,
                line_height: 12.,
                padding_x: 2.,
                padding_y: 3.,
                ..TextConfig::node()
            },
        )
    };
    let natural = measure(Auto, Auto)?;
    assert_eq!(natural.lines, ["中文字符", "", "AA", ""]);
    assert_eq!(
        natural.size,
        Size {
            width: 44.,
            height: 54.
        }
    );
    let wrapped = measure(Fixed(24.), Auto)?;
    assert!(wrapped.wrapped);
    assert_eq!(wrapped.lines, ["中文", "字符", "", "AA", ""]);
    assert_eq!(
        wrapped.size,
        Size {
            width: 24.,
            height: 66.
        }
    );
    for (width, expected) in [(Auto, 44.), (Fixed(24.), 24.)] {
        let fixed = measure(width, Fixed(18.))?;
        assert_eq!(
            fixed.size,
            Size {
                width: expected,
                height: 18.
            }
        );
        assert_eq!(fixed.lines, natural.lines);
        assert!(!fixed.wrapped);
    }
    Ok(())
}

#[test]
fn text_breaks_at_words_and_always_advances_on_narrow_lines() -> Result<(), LayoutError> {
    let mut config = TextConfig {
        width: Dimension::Fixed(70.),
        ..TextConfig::node()
    };
    assert_eq!(
        TextLayout::measure("one two", &config)?.lines,
        ["one", "two"]
    );
    config.width = Dimension::Fixed(1.);
    let narrow = TextLayout::measure("abc图", &config)?;
    assert_eq!(narrow.lines, ["a", "b", "c", "图"]);
    assert_eq!(narrow.size.width, 1.);
    Ok(())
}
