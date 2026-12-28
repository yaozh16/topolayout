//! Containment, shared targets and routes between sibling groups.
use topolayout::*;

fn child(g: &mut Graph, parent: &str, name: &str, w: f64, h: f64) -> Result<NodeId, LayoutError> {
    let id = g.add_node(name, w, h)?;
    g.set_parent(name, parent)?;
    Ok(id)
}

fn assert_inside(frame: Rect, node: Rect) {
    assert!(frame.x < node.x && node.right() < frame.right());
    assert!(frame.y < node.y && node.bottom() < frame.bottom());
}

fn assert_clear_routes(layout: &LayoutResult) {
    for edge in &layout.edges {
        assert!(layout.nodes[edge.source].bounds.contains(edge.points[0]));
        assert!(
            layout.nodes[edge.target]
                .bounds
                .contains(*edge.points.last().unwrap())
        );
        for p in edge.points.windows(2) {
            assert!(p[0].x == p[1].x || p[0].y == p[1].y);
            for node in &layout.nodes {
                assert!(!node.bounds.crosses(p[0], p[1]), "{node:?} {edge:?}");
            }
        }
    }
}

#[test]
fn named_edges_touch_nested_group_frames_and_follow_collapses() -> Result<(), LayoutError> {
    let mut graph = Graph::new();
    let outer = graph.add_group("outer")?;
    let a = graph.add_group("a")?;
    let b = graph.add_group("b")?;
    graph.set_parent("a", "outer")?;
    graph.set_parent("b", "outer")?;
    let link = graph.add_edge("a", "b")?;
    child(&mut graph, "a", "first", 80., 36.)?;
    child(&mut graph, "b", "second", 80., 36.)?;
    graph.add_default_node("end")?;
    let exit = graph.add_edge("b", "end")?;

    let layout = graph.layout()?;
    let edge = &layout.edges[link];
    assert_eq!(layout.endpoint(edge.source), Endpoint::Group(a));
    assert_eq!(layout.endpoint(edge.target), Endpoint::Group(b));
    assert_eq!(edge.points[0].y, layout.groups[a].bounds.bottom());
    assert_eq!(edge.points.last().unwrap().y, layout.groups[b].bounds.y);
    assert_eq!(
        layout.edges[exit].points[0].y,
        layout.groups[b].bounds.bottom()
    );

    let mut spec = ViewSpec::new();
    spec.collapse_group(outer)?;
    let view = graph.layout_view(&spec, &LayoutOptions::default())?;
    let GroupTarget::Collapsed(proxy) = view.origins.group_map[outer] else {
        panic!()
    };
    assert_eq!(view.origins.edge_map[link], EdgeTarget::Internal(proxy));
    assert_eq!(view.geometry.edges[0].source, proxy);
    Ok(())
}

#[test]
fn equal_group_size_uses_measured_extents_and_preserves_local_positions() -> Result<(), LayoutError>
{
    let mut graph = Graph::new();
    let wide = graph.add_group("wide")?;
    let tall = graph.add_group("tall")?;
    let small = graph.add_group("small")?;
    child(&mut graph, "wide", "a", 180., 40.)?;
    let b = child(&mut graph, "tall", "b", 60., 120.)?;
    let c = child(&mut graph, "small", "c", 40., 20.)?;
    graph.pin("c", 5., 7.)?;
    let original = graph.layout()?;
    let width = original.groups[wide].bounds.width;
    let height = original.groups[tall].bounds.height;

    graph.equal_group_size(&["wide", "tall"])?;
    graph.equal_group_size(&["small", "tall"])?;
    graph.align(Axis::Y, &["wide", "tall", "small"])?;
    let drawing = graph.layout()?;
    for (group, node) in drawing.groups.iter().zip(&drawing.nodes) {
        let frame = group.bounds;
        assert_eq!((frame.width, frame.height), (width, height));
        assert_eq!(frame.y, drawing.groups[wide].bounds.y);
        assert_inside(frame, node.bounds);
    }
    let frame = drawing.groups[tall].bounds;
    let center = |r: Rect| r.x + r.width / 2.;
    assert_eq!(center(frame), center(drawing.nodes[b].bounds));
    let offset = |r: &LayoutResult| r.nodes[c].bounds.x - r.groups[small].bounds.x;
    assert_eq!(offset(&drawing), offset(&original));

    let mut view = ViewSpec::new();
    view.collapse_group(small)?;
    let compact = graph.layout_view(&view, &LayoutOptions::default())?;
    let marker = compact.geometry.nodes[compact.origins.node_map[c]].bounds;
    assert_eq!((marker.width, marker.height), (96., 40.));
    Ok(())
}

#[test]
fn nested_groups_keep_shared_nodes_inside_their_common_parent() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    let outer = g.add_group("outer")?;
    let left = g.add_group("left")?;
    let right = g.add_group("right")?;
    g.set_parent("left", "outer")?;
    g.set_parent("right", "outer")?;
    assert_eq!(g.set_parent("outer", "left"), Err(LayoutError::GroupCycle));

    let a = child(&mut g, "left", "a", 100., 40.)?;
    let b = child(&mut g, "left", "b", 100., 40.)?;
    let c = child(&mut g, "right", "c", 100., 40.)?;
    let d = child(&mut g, "right", "d", 100., 40.)?;
    let shared = child(&mut g, "outer", "shared", 100., 40.)?;
    let external = g.add_node("external", 80., 40.)?;
    for (from, to) in [
        (a, b),
        (c, d),
        (b, shared),
        (d, shared),
        (b, d),
        (d, b),
        (external, a),
        (shared, external),
    ] {
        g.add_edge_by_id(from, to)?;
    }

    for direction in [
        Direction::TopToBottom,
        Direction::BottomToTop,
        Direction::LeftToRight,
        Direction::RightToLeft,
    ] {
        let r = g.layout_with(&LayoutOptions::default().direction(direction))?;
        assert_eq!(r.nodes.len(), 6);
        assert_eq!(r.edges.len(), 8);
        assert!(!r.groups[left].bounds.overlaps(r.groups[right].bounds));
        for (item, parent) in [
            (a, left),
            (b, left),
            (c, right),
            (d, right),
            (shared, outer),
        ] {
            assert_inside(r.groups[parent].bounds, r.nodes[item].bounds);
        }
        assert_clear_routes(&r);
    }
    Ok(())
}

#[test]
fn nested_peers_preserve_alignment_ports_and_rank_spacing() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    g.add_group("outer")?;
    let left = g.add_group("left")?;
    let right = g.add_group("right")?;
    g.set_parent("left", "outer")?;
    g.set_parent("right", "outer")?;
    g.order(Axis::X, &["left", "right"])?;
    g.align(Axis::Y, &["left", "right"])?;

    let a = child(&mut g, "left", "a", 96., 40.)?;
    let b = child(&mut g, "right", "b", 96., 40.)?;
    let u = child(&mut g, "left", "u", 100., 48.)?;
    let v = child(&mut g, "right", "v", 100., 48.)?;
    let shared = child(&mut g, "outer", "shared", 240., 40.)?;
    let input = g.add_node("input", 96., 48.)?;
    let entry = g.add_edge_by_id(input, a)?;
    g.add_edge_by_id(a, u)?;
    g.add_edge_by_id(b, v)?;
    let forward = g.add_edge_by_id(u, v)?;
    let reverse = g.add_edge_by_id(v, u)?;
    let exits = [g.add_edge_by_id(u, shared)?, g.add_edge_by_id(v, shared)?];
    let port = Port {
        side: Side::Right,
        offset: 0.35,
    };
    g.set_ports(forward, Some(port), None)?;

    let options = LayoutOptions::default().rank_spacing(48.);
    let r = g.layout_with(&options)?;
    assert_eq!(r.groups.len(), 3);
    let (left, right) = (r.groups[left].bounds, r.groups[right].bounds);
    assert_eq!(left.y, right.y);
    assert_eq!(left.bottom(), right.bottom());
    assert!(left.right() < right.x);

    // The fixed port and the return path occupy distinct horizontal lanes.
    let forward = &r.edges[forward].points;
    let reverse = &r.edges[reverse].points;
    assert_eq!(forward[0], port.point(r.nodes[u].bounds));
    assert_ne!(forward[0].y, reverse[0].y);
    for line in [forward, reverse] {
        assert_eq!(line.len(), 2);
        assert_eq!(line[0].y, line[1].y);
    }

    // One bend per exit reaches the shared node on the next rank.
    let target = r.nodes[shared].bounds;
    assert_eq!(target.x + target.width / 2., r.width / 2.);
    for id in exits {
        let edge = &r.edges[id];
        let source = r.nodes[edge.source].bounds;
        assert_eq!(target.y - source.bottom(), options.rank_spacing);
        assert_eq!(edge.points.len(), 3);
        assert_eq!(edge.points[0].x, source.x + source.width / 2.);
        assert!(target.contains(edge.points[2]));
    }
    assert_eq!(r.edges[entry].points.len(), 4);
    Ok(())
}

#[test]
fn peer_groups_face_inward_and_center_two_shared_targets() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    let left = g.add_group("left")?;
    let right = g.add_group("right")?;
    let a = child(&mut g, "left", "a", 96., 40.)?;
    let b = child(&mut g, "right", "b", 96., 40.)?;
    let u = child(&mut g, "left", "u", 96., 40.)?;
    let v = child(&mut g, "right", "v", 96., 40.)?;
    let near = g.add_node("near", 96., 40.)?;
    let x = child(&mut g, "left", "x", 96., 40.)?;
    let y = child(&mut g, "right", "y", 96., 40.)?;
    let far = g.add_node("far", 96., 40.)?;
    let links = [
        (a, u),
        (b, v),
        (u, near),
        (v, near),
        (u, v),
        (v, u),
        (a, x),
        (b, y),
        (x, far),
        (y, far),
    ];
    for (from, to) in links {
        g.add_edge_by_id(from, to)?;
    }
    let r = g.layout()?;
    assert_eq!(r.groups.len(), 2);
    assert_eq!(r.nodes.len(), 8);
    let node = |i: NodeId| r.nodes[i].bounds;
    let (left, right) = (r.groups[left].bounds, r.groups[right].bounds);
    assert!(left.right() < right.x);
    assert_eq!(left.y, right.y);
    for (frame, members) in [(left, [a, u, x]), (right, [b, v, y])] {
        for member in members {
            assert_inside(frame, node(member));
        }
        assert!(!frame.overlaps(node(near)) && !frame.overlaps(node(far)));
    }
    for (p, q) in [(a, b), (u, v), (x, y)] {
        assert_eq!(node(p).y, node(q).y);
    }
    assert!(node(x).right() < node(u).x && node(v).right() < node(y).x);
    assert!(left.bottom() < node(near).y && node(near).bottom() < node(far).y);
    for i in [near, far] {
        assert_eq!(node(i).x + node(i).width / 2., r.width / 2.);
    }

    // The inner pair connects directly. The outer branches reach the farther target.
    assert_eq!(r.edges.len(), links.len());
    assert_clear_routes(&r);
    let mut lanes = Vec::new();
    for (edge, (from, to)) in r.edges.iter().zip(links) {
        assert_eq!((edge.source, edge.target), (from, to));
        if (from, to) == (u, v) || (from, to) == (v, u) {
            assert_eq!(edge.points.len(), 2);
            assert_eq!(edge.points[0].y, edge.points[1].y);
            lanes.push(edge.points[0].y);
        } else if to == near || to == far {
            assert_eq!(edge.points.len(), 3);
        }
    }
    assert_eq!(lanes.len(), 2);
    assert_ne!(lanes[0], lanes[1]);
    Ok(())
}

#[test]
fn peer_contacts_follow_flow_and_survive_packing() -> Result<(), LayoutError> {
    // Two nested groups with different sizes, a shared input and a shared
    // output. Declare the nodes and the links in different orders.
    let mut g = Graph::new();
    g.add_group("outer")?;
    for group in ["east", "west"] {
        g.add_group(group)?;
        g.set_parent(group, "outer")?;
    }
    for (name, group, w, h) in [
        ("unrelated", "outer", 60., 30.),
        ("output", "outer", 300., 240.),
        ("w", "west", 110., 50.),
        ("input", "outer", 50., 30.),
        ("e", "east", 74., 34.),
        ("helper", "east", 52., 40.),
    ] {
        child(&mut g, group, name, w, h)?;
    }
    for (a, b) in [
        ("e", "w"),
        ("input", "w"),
        ("w", "output"),
        ("w", "e"),
        ("e", "output"),
        ("input", "e"),
        ("e", "w"),
    ] {
        g.add_edge(a, b)?;
    }
    for (dir, horizontal, reverse) in [
        (Direction::TopToBottom, false, false),
        (Direction::BottomToTop, false, true),
        (Direction::LeftToRight, true, false),
        (Direction::RightToLeft, true, true),
    ] {
        let opt = LayoutOptions::default().direction(dir).port_spacing(5.);
        let r = g.layout_with(&opt)?;
        assert_eq!(r, g.layout_with(&opt)?);
        assert_clear_routes(&r);
        let axis = |p: Point| if horizontal { p.x } else { p.y };
        let mut lanes = vec![];
        for e in &r.edges {
            let p = &e.points;
            if matches!(e.id, 0 | 3 | 6) {
                assert_eq!(p.len(), 2);
                assert_eq!(axis(p[0]), axis(p[1]));
                lanes.push(axis(p[0]));
            } else {
                assert_eq!(p.len(), 3);
                assert_eq!(axis(p[0]) > axis(p[2]), reverse);
            }
        }
        assert!(lanes.windows(2).all(|p| p[1] - p[0] == 5.));
    }
    Ok(())
}

#[test]
fn reciprocal_links_preserve_explicit_ports_and_one_way_ranks() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    for (name, group) in [("u", "upper"), ("v", "lower")] {
        g.add_group(group)?;
        child(&mut g, group, name, 50., 24.)?;
    }
    let id = g.add_edge("u", "v")?;
    let forward = g.layout()?;
    assert!(forward.groups[0].bounds.bottom() < forward.groups[1].bounds.y);
    g.add_edge("v", "u")?;
    let peers = g.layout()?;
    assert_eq!(peers.groups[0].bounds.y, peers.groups[1].bounds.y);
    assert!(peers.edges.iter().all(|e| e.points.len() == 2));

    let port = Port {
        side: Side::Bottom,
        offset: 0.25,
    };
    g.set_ports(id, Some(port), None)?;
    let manual = g.layout()?;
    assert_eq!(
        manual.edges[id].points[0],
        port.point(manual.nodes[0].bounds)
    );
    Ok(())
}

#[test]
fn blocked_shared_exits_route_around_other_children() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    g.add_node("sink", 90., 28.)?;
    for (group, contact, obstacle) in [("A", "a", "x"), ("B", "b", "y")] {
        g.add_group(group)?;
        for member in [contact, obstacle] {
            child(&mut g, group, member, 90., 32.)?;
        }
        g.add_edge(contact, obstacle)?;
        g.add_edge(contact, "sink")?;
    }
    g.add_edge("a", "b")?;
    g.add_edge("b", "a")?;
    let drawing = g.layout()?;
    for edge in &drawing.edges {
        for p in edge.points.windows(2) {
            assert!(drawing.nodes.iter().all(|n| !n.bounds.crosses(p[0], p[1])));
        }
    }
    Ok(())
}

fn share_run(a: &[Point], b: &[Point]) -> bool {
    let overlap = |p: f64, q: f64, r: f64, s: f64| p.min(q).max(r.min(s)) < p.max(q).min(r.max(s));
    a.windows(2).any(|p| {
        b.windows(2).any(|q| {
            let vertical = p[0].x == p[1].x && q[0].x == q[1].x && p[0].x == q[0].x;
            let horizontal = p[0].y == p[1].y && q[0].y == q[1].y && p[0].y == q[0].y;
            vertical && overlap(p[0].y, p[1].y, q[0].y, q[1].y)
                || horizontal && overlap(p[0].x, p[1].x, q[0].x, q[1].x)
        })
    })
}

#[test]
fn independent_routes_keep_local_and_external_contacts_separate() -> Result<(), LayoutError> {
    let mut graph = Graph::new();
    graph.add_group("outer")?;
    graph.add_group("inner")?;
    graph.set_parent("inner", "outer")?;
    child(&mut graph, "inner", "a", 100., 50.)?;
    child(&mut graph, "inner", "b", 100., 50.)?;
    graph.add_edge("a", "b")?;
    for name in ["x", "y", "z"] {
        graph.add_node(name, 100., 50.)?;
        graph.add_edge("a", name)?;
    }
    for dir in [
        Direction::TopToBottom,
        Direction::BottomToTop,
        Direction::LeftToRight,
        Direction::RightToLeft,
    ] {
        let options = LayoutOptions::default()
            .bundling(Bundling::Off)
            .direction(dir);
        let drawing = graph.layout_with(&options)?;
        assert_clear_routes(&drawing);
        for (i, e) in drawing.edges.iter().enumerate() {
            for other in &drawing.edges[..i] {
                assert_ne!(e.points[0], other.points[0]);
                assert!(
                    !share_run(&e.points, &other.points),
                    "{dir:?} {e:?} {other:?}"
                );
            }
        }
    }
    Ok(())
}
