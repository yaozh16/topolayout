//! Geometry checks for branch symmetry, long connections and line crossings.
use topolayout::*;

const DIRECTIONS: [Direction; 4] = [
    Direction::TopToBottom,
    Direction::BottomToTop,
    Direction::LeftToRight,
    Direction::RightToLeft,
];

fn sample(name: &str) -> Graph {
    sample_with_labels(name, None)
}

fn sample_with_labels(name: &str, label: Option<EdgeLabel>) -> Graph {
    let row = include_str!("data/graphs.txt")
        .lines()
        .find(|r| r.starts_with(name))
        .unwrap();
    let mut graph = Graph::new();
    let mut items = row.split_whitespace().skip(1);
    for i in 0..items.next().unwrap().parse::<usize>().unwrap() {
        graph.add_node(i.to_string(), 96., 40.).unwrap();
    }
    for pair in items {
        let edge = graph.add_edge(&pair[..1], &pair[1..]).unwrap();
        if let Some(label) = &label {
            graph.set_edge_label(edge, label.clone()).unwrap();
        }
    }
    graph
}

fn centers(g: &Graph, dir: Direction) -> Vec<f64> {
    let r = g
        .layout_with(&LayoutOptions::default().direction(dir))
        .unwrap();
    r.nodes
        .iter()
        .map(|n| {
            let b = n.bounds;
            match dir {
                Direction::TopToBottom | Direction::BottomToTop => b.x + b.width / 2.,
                _ => b.y + b.height / 2.,
            }
        })
        .collect()
}

#[test]
fn center_both_subtrees() {
    let g = sample("T07");
    for dir in DIRECTIONS {
        let x = centers(&g, dir);
        for (parent, a, b) in [(0, 1, 2), (1, 3, 4), (2, 5, 6)] {
            assert_eq!(2. * x[parent], x[a] + x[b]);
        }
    }
}

#[test]
fn spine_and_return_lanes() {
    for (name, bends) in [("T09", 12), ("T10", 8)] {
        let g = sample(name);
        for dir in DIRECTIONS {
            let xs = centers(&g, dir);
            assert!(xs.iter().all(|x| *x == xs[0]));
            let opts = LayoutOptions::default()
                .direction(dir)
                .line_jump(LineJump::Arc);
            let r = g.layout_with(&opts).unwrap();
            assert_eq!(r.edges.iter().filter(|e| e.points.len() == 2).count(), 4);
            assert_eq!(
                r.edges.iter().map(|e| e.points.len() - 2).sum::<usize>(),
                bends
            );
            assert!(r.jumps.is_empty());
            for e in &r.edges {
                for p in e.points.windows(2) {
                    assert!(r.nodes.iter().all(|n| !n.bounds.crosses(p[0], p[1])));
                }
            }
        }
    }
}

#[test]
fn jumps_are_optional_sorted_and_preserve_routes() {
    let g = sample("T16");
    let mut cache = LayoutSession::new();
    for dir in DIRECTIONS {
        let base = LayoutOptions::default().direction(dir);
        let default = g.layout_with(&base).unwrap();
        assert_eq!(default.jumps.len(), 18);
        assert!(default.jumps.iter().all(|j| j.style == LineJump::Arc));
        let plain = g.layout_with(&base.line_jump(LineJump::None)).unwrap();
        assert!(plain.jumps.is_empty());
        assert!(plain.width * plain.height < 140352.);
        for style in [LineJump::Arc, LineJump::Gap] {
            let options = base.line_jump(style);
            let r = g.layout_with(&options).unwrap();
            assert_eq!(plain.edges, r.edges);
            assert_eq!(plain.nodes, r.nodes);
            assert_eq!(r.jumps.len(), 18);
            assert_eq!(r, cache.layout(&g, &options).unwrap());
            assert_eq!(r, cache.layout(&g, &options).unwrap());
            assert_eq!(
                r,
                g.layout_view(&ViewSpec::new(), &options).unwrap().geometry
            );
            let mut prev = None;
            for j in &r.jumps {
                let path = &r.edges[j.edge].points;
                let (a, b) = (path[j.segment], path[j.segment + 1]);
                let dist = |p: Point| (p.x - j.center.x).abs() + (p.y - j.center.y).abs();
                assert!(j.radius > 0. && j.radius <= 5.);
                assert_eq!(j.style, style);
                assert!(dist(a) > j.radius && dist(b) > j.radius);
                assert_eq!(dist(a) + dist(b), (b.x - a.x).abs() + (b.y - a.y).abs());
                if let Some((edge, segment, length)) = prev {
                    assert!((j.edge, j.segment, dist(a)) > (edge, segment, length));
                }
                prev = Some((j.edge, j.segment, dist(a) + 2. * j.radius));
            }
        }
    }
}

#[test]
fn crowded_crossings_use_gaps_and_branches_stay_connected() {
    let opts = LayoutOptions::default()
        .line_jump(LineJump::Arc)
        .jump_radius(100.);
    let r = sample("T16").layout_with(&opts).unwrap();
    assert!(
        r.jumps
            .iter()
            .any(|j| j.style == LineJump::Gap && j.radius < 100.)
    );
    for case in ["T07", "T11", "T12", "T13", "T18"] {
        let mut g = Graph::new();
        if case == "T18" {
            for i in 0..46 {
                g.add_node(i.to_string(), 96., 40.).unwrap();
            }
            for i in 2..46 {
                for (a, b) in [(0, i), (1, i), (i, 1)] {
                    g.add_edge_by_id(a, b).unwrap();
                }
            }
        } else {
            g = sample(case);
        }
        assert!(g.layout_with(&opts).unwrap().jumps.is_empty());
    }
    let straight = opts.routing(Routing::Straight);
    assert!(
        sample("T16")
            .layout_with(&straight)
            .unwrap()
            .jumps
            .is_empty()
    );
}

#[test]
fn wide_terminals_accept_shortcuts_and_nested_arcs_use_canvas_coordinates() {
    let mut g = Graph::new();
    g.add_node("wide", 360., 48.).unwrap();
    g.add_node("inner", 60., 32.).unwrap();
    g.add_node("out", 90., 48.).unwrap();
    for (a, b) in [(0, 1), (1, 2), (0, 2)] {
        g.add_edge_by_id(a, b).unwrap();
    }
    let r = g.layout().unwrap();
    assert_eq!(r.width, 360.);
    assert_eq!(r.edges[2].points.len(), 4);
    assert!(
        r.edges[2]
            .points
            .windows(2)
            .all(|p| !r.nodes[1].bounds.crosses(p[0], p[1]))
    );

    let mut g = sample("T16");
    g.add_group("outer").unwrap();
    for id in 0..9 {
        g.set_parent(&id.to_string(), "outer").unwrap()
    }
    let opts = LayoutOptions::default().line_jump(LineJump::Arc);
    let r = g.layout_with(&opts).unwrap();
    assert_eq!(r.jumps.len(), 18);
    for j in r.jumps {
        let p = &r.edges[j.edge].points;
        assert!(r.groups[0].bounds.contains(j.center));
        let (a, b) = (p[j.segment], p[j.segment + 1]);
        assert_eq!(a.x, j.center.x);
        assert_eq!(b.x, j.center.x);
        assert!(a.y < j.center.y && j.center.y < b.y);
    }
}

#[test]
fn rounded_bends_keep_straight_runs_clear_of_nodes_and_jumps() {
    let point = |x, y| Point { x, y };
    let mut layout = LayoutResult {
        edges: vec![EdgeLayout {
            id: 0,
            source: 0,
            target: 1,
            label: None,
            points: vec![
                point(0., 0.),
                point(40., 0.),
                point(40., 40.),
                point(80., 40.),
                point(80., 46.),
                point(120., 46.),
            ],
        }],
        ..LayoutResult::default()
    };
    let bends: Vec<_> = layout.rounded_corners().collect();
    assert_eq!(bends.len(), 4);
    assert_eq!(bends[0].start, point(32., 0.));
    assert_eq!(bends[0].end, point(40., 8.));
    assert!(bends[0].clockwise && !bends[1].clockwise);
    // The two turns share a six-unit vertical run.
    assert_eq!(bends[2].end, point(80., 43.));
    assert_eq!(bends[2].end, bends[3].start);

    // Rounding the second bend would cut through the corner of this node.
    layout.nodes.push(NodeLayout {
        id: 2,
        bounds: Rect {
            x: 40.,
            y: 30.,
            width: 10.,
            height: 10.,
        },
    });
    for style in [LineJump::Arc, LineJump::Gap] {
        layout.jumps = vec![JumpLayout {
            edge: 0,
            segment: 0,
            center: point(30., 0.),
            radius: 5.,
            side: Side::Top,
            style,
        }];
        let bends: Vec<_> = layout.rounded_corners().collect();
        assert_eq!(bends.len(), 3);
        assert!(bends[0].start.x >= 35. && bends[0].start.x < 40.);
        assert_eq!(bends[1].point, 3);
        let inset = layout.rounded_corners_with_bounds(|b| Rect {
            x: b.x + 2.,
            width: b.width - 2.,
            ..b
        });
        assert_eq!(inset.count(), 4);
    }
}

#[test]
fn layout_reserves_space_for_multiline_labels_and_updates_cached_components() {
    let mut graph = Graph::new();
    for name in ["cli", "engine", "next"] {
        graph.add_node(name, 80., 32.).unwrap();
    }
    let id = graph.add_edge("cli", "engine").unwrap();
    graph.add_edge("engine", "next").unwrap();
    let mut session = LayoutSession::new();
    for direction in DIRECTIONS {
        let options = LayoutOptions::default().direction(direction);
        graph
            .set_edge_label(id, EdgeLabel::new(Vec::<String>::new()))
            .unwrap();
        let plain = session.layout(&graph, &options).unwrap();
        let text = ["hello", "line2", "第三行", "a much wider line"];
        let label = EdgeLabel::new(text);
        let size = label.size;
        graph.set_edge_label(id, label).unwrap();
        let layout = session.layout(&graph, &options).unwrap();
        assert_eq!(layout, graph.layout_with(&options).unwrap());
        assert_eq!(layout, session.layout(&graph, &options).unwrap());
        assert_eq!(session.reused_components(), 1);
        let caption = layout.edges[id].label.as_ref().unwrap();
        assert_eq!(caption.text, text);
        assert_eq!(caption.bounds.width, size.width);
        assert_eq!(caption.bounds.height, size.height);
        assert!(caption.leader().is_none());
        assert!(layout.edges[1].label.is_none());
        let span = |e: &EdgeLayout| {
            let (a, b) = (e.points[0], e.points[1]);
            (b.x - a.x).hypot(b.y - a.y)
        };
        assert!(span(&layout.edges[id]) > span(&plain.edges[id]));
        assert_eq!(span(&layout.edges[1]), span(&plain.edges[1]));
        assert!(caption.bounds.x >= 0. && caption.bounds.right() <= layout.width);
        assert!(caption.bounds.y >= 0. && caption.bounds.bottom() <= layout.height);
    }
}

#[test]
fn labels_can_sit_inside_the_clearance_of_their_own_segment() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    g.add_default_node("a")?;
    g.add_default_node("b")?;
    let id = g.add_edge("a", "b")?;
    g.set_edge_label(id, EdgeLabel::new(["request", "response"]))?;
    let mut session = LayoutSession::new();
    for direction in DIRECTIONS {
        for gap in [1., 9.] {
            let options = LayoutOptions::default()
                .direction(direction)
                .edge_label_gap(gap)
                .edge_label_clearance(4.);
            let drawing = g.layout_with(&options)?;
            assert_eq!(drawing, session.layout(&g, &options)?);
            let caption = drawing.edges[id].label.as_ref().unwrap();
            let b = caption.bounds;
            let a = caption.anchor;
            let dx = a.x - a.x.clamp(b.x, b.right());
            let dy = a.y - a.y.clamp(b.y, b.bottom());
            assert_eq!(dx.hypot(dy), gap);
            assert!(caption.leader().is_none());
        }
    }
    Ok(())
}

#[test]
fn automatic_labels_keep_pins_and_clear_dense_routing() {
    let mut pinned = Graph::new();
    pinned.add_node("a", 40., 20.).unwrap();
    pinned.add_node("b", 40., 20.).unwrap();
    pinned.pin("a", 0., 0.).unwrap();
    pinned.pin("b", 100., 0.).unwrap();
    let id = pinned.add_edge("a", "b").unwrap();
    pinned
        .set_edge_label(id, EdgeLabel::new(["pinned"]))
        .unwrap();
    let layout = pinned.layout().unwrap();
    assert_eq!(
        (layout.nodes[0].bounds.x, layout.nodes[0].bounds.y),
        (0., 0.)
    );
    assert_eq!(
        (layout.nodes[1].bounds.x, layout.nodes[1].bounds.y),
        (100., 0.)
    );
    assert!(layout.edges[id].label.as_ref().unwrap().bounds.y >= 0.);

    for name in ["T09", "T11", "T12", "T16"] {
        let graph = sample_with_labels(name, Some(EdgeLabel::new(["read", "data"])));
        for direction in DIRECTIONS {
            let layout = graph
                .layout_with(&LayoutOptions::default().direction(direction))
                .unwrap();
            for edge in &layout.edges {
                let label = edge.label.as_ref().unwrap();
                let b = label.bounds;
                assert!(b.x >= 0. && b.right() <= layout.width + 1e-6);
                assert!(b.y >= 0. && b.bottom() <= layout.height + 1e-6);
                assert!(layout.nodes.iter().all(|n| !b.overlaps(n.bounds)));
                assert!(
                    layout
                        .edges
                        .iter()
                        .all(|e| e.points.windows(2).all(|p| !b.crosses(p[0], p[1])))
                );
                assert!(
                    layout.edges[..edge.id]
                        .iter()
                        .all(|e| !b.overlaps(e.label.as_ref().unwrap().bounds))
                );
                assert!(layout.jumps.iter().all(|j| !b.contains(j.center)));
                let i = label.segment;
                let (p, q) = (edge.points[i], edge.points[i + 1]);
                assert!(label.anchor.x >= p.x.min(q.x) && label.anchor.x <= p.x.max(q.x));
                assert!(label.anchor.y >= p.y.min(q.y) && label.anchor.y <= p.y.max(q.y));
            }
        }
    }
}

#[test]
fn edge_labels_clear_routes_nodes_and_each_other() {
    for name in ["T09", "T11", "T12", "T16"] {
        let graph = sample(name);
        for direction in DIRECTIONS {
            let options = LayoutOptions::default()
                .direction(direction)
                .line_jump(LineJump::Arc);
            let layout = graph.layout_with(&options).unwrap();
            let labels: Vec<_> = layout
                .edges
                .iter()
                .rev()
                .map(|e| {
                    (
                        e.id,
                        Size {
                            width: if e.id % 2 == 0 { 124. } else { 44. },
                            height: 26.,
                        },
                    )
                })
                .collect();
            let placed = layout.place_edge_labels(&labels, &[]).unwrap();
            assert_eq!(placed.len(), labels.len());
            assert_eq!(placed, layout.place_edge_labels(&labels, &[]).unwrap());
            for (i, l) in placed.iter().enumerate() {
                let b = l.bounds;
                assert_eq!(l.edge, labels[i].0);
                assert_eq!(b.width, labels[i].1.width);
                assert_eq!(b.height, labels[i].1.height);
                if let Some([start, end]) = l.leader() {
                    assert_eq!(start, l.anchor);
                    assert!(b.contains(end));
                    assert!(
                        end.x == b.x || end.x == b.right() || end.y == b.y || end.y == b.bottom()
                    );
                }
                let path = &layout.edges[l.edge].points;
                let (a, c) = (path[l.segment], path[l.segment + 1]);
                assert!(l.anchor.x >= a.x.min(c.x) && l.anchor.x <= a.x.max(c.x));
                assert!(l.anchor.y >= a.y.min(c.y) && l.anchor.y <= a.y.max(c.y));
                assert!(layout.nodes.iter().all(|n| !b.overlaps(n.bounds)));
                assert!(placed[..i].iter().all(|other| !b.overlaps(other.bounds)));
                assert!(
                    layout
                        .edges
                        .iter()
                        .flat_map(|e| e.points.windows(2))
                        .all(|p| !b.crosses(p[0], p[1]))
                );
                assert!(layout.jumps.iter().all(|j| !b.contains(j.center)));
            }
        }
    }
}

#[test]
fn label_uses_the_free_side_of_a_segment() {
    let mut graph = Graph::new();
    graph.add_node("a", 80., 40.).unwrap();
    graph.add_node("b", 80., 40.).unwrap();
    let e = graph.add_edge("a", "b").unwrap();
    let layout = graph.layout().unwrap();
    let path = &layout.edges[e].points;
    let size = Size {
        width: 90.,
        height: 26.,
    };
    let label = &layout.place_edge_labels(&[(e, size)], &[]).unwrap()[0];
    assert_eq!(label.anchor.y, (path[0].y + path[1].y) / 2.);
    assert_eq!(label.anchor.x, path[0].x);
    assert!(label.leader().is_none());
    let moved = &layout
        .place_edge_labels(&[(e, size)], &[label.bounds])
        .unwrap()[0];
    assert_eq!(label.anchor, moved.anchor);
    assert!(!moved.bounds.overlaps(label.bounds));
    assert!(moved.bounds.right() < label.anchor.x || label.bounds.right() < moved.anchor.x);
}
