//! Straight cross-group routes and the detours that must survive expansion.
use topolayout::*;

#[test]
fn aligned_pairs_use_facing_centers_in_every_direction() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    g.add_group("worker")?;
    for name in ["a", "b", "c", "d"] {
        g.add_node(name, 96., 40.)?;
    }
    for (from, to) in [("a", "c"), ("b", "d")] {
        g.set_parent(to, "worker")?;
        let id = g.add_edge(from, to)?;
        g.set_edge_label(id, EdgeLabel::new(["POST", "/jobs"]))?;
    }
    let options = LayoutOptions::default()
        .rank_spacing(96.)
        .edge_spacing(28.)
        .node_spacing(44.);
    for (dir, from, to) in [
        (Direction::TopToBottom, Side::Bottom, Side::Top),
        (Direction::BottomToTop, Side::Top, Side::Bottom),
        (Direction::LeftToRight, Side::Right, Side::Left),
        (Direction::RightToLeft, Side::Left, Side::Right),
    ] {
        for mode in [Bundling::Auto, Bundling::Off] {
            let drawing = g.layout_with(&options.direction(dir).bundling(mode))?;
            let center =
                |i: NodeId, side| Port { side, offset: 0.5 }.point(drawing.nodes[i].bounds);
            for edge in &drawing.edges {
                let a = center(edge.source, from);
                let b = center(edge.target, to);
                assert_eq!(edge.points, [a, b], "{dir:?} {mode:?}");
                assert_eq!((a.x - b.x).abs() + (a.y - b.y).abs(), 152.);
                let label = edge.label.as_ref().unwrap();
                assert_eq!(label.segment, 0);
                let p = label.anchor;
                assert!((a.x.min(b.x)..=a.x.max(b.x)).contains(&p.x));
                assert!((a.y.min(b.y)..=a.y.max(b.y)).contains(&p.y));
            }
        }
    }
    Ok(())
}

fn pinned(g: &mut Graph, name: &str, x: f64, y: f64) -> Result<(), LayoutError> {
    g.add_node(name, 80., 40.)?;
    g.pin(name, x, y)
}

// The second child puts the group entrance well to the right of the target.
fn aligned() -> Result<Graph, LayoutError> {
    let mut g = Graph::new();
    pinned(&mut g, "source", 100., 0.)?;
    g.add_group("outer")?;
    g.pin("outer", 76., 260.)?;
    pinned(&mut g, "target", 0., 0.)?;
    pinned(&mut g, "extra", 180., 0.)?;
    g.set_parent("target", "outer")?;
    g.set_parent("extra", "outer")?;
    g.add_edge("source", "target")?;
    Ok(g)
}

#[test]
fn orthogonal_routes_use_the_middle_of_the_shared_span() -> Result<(), LayoutError> {
    let mut g = aligned()?;
    let straight = g.layout_with(&LayoutOptions::default().routing(Routing::Straight))?;
    let path = &straight.edges[0].points;
    // Straight routing connects directly to the group gate, even on a diagonal.
    assert_ne!(path[0].x, path[1].x);
    assert_ne!(path[0].y, path[1].y);

    g.resize("target", 78., 40.)?;
    let drawing = g.layout()?;
    let path = &drawing.edges[0].points;
    assert_eq!(
        path,
        &[Point { x: 139., y: 40. }, Point { x: 139., y: 284. }]
    );

    // A fixed contact outside the shared span still needs a bend.
    g.set_ports(0, port(Side::Bottom, 1.), None)?;
    let drawing = g.layout()?;
    assert_eq!(drawing.edges[0].points[0].x, 180.);
    assert!(drawing.edges[0].points.len() > 2);
    Ok(())
}

#[test]
fn a_horizontal_shortcut_can_widen_a_crowded_target_gap() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    g.add_group("inputs")?;
    g.add_group("artifacts")?;
    for name in ["json", "puml", "so", "bin"] {
        g.add_default_node(name)?;
    }
    g.resize("json", 96., 80.)?;
    g.set_parent("json", "inputs")?;
    g.set_parent("puml", "inputs")?;
    g.set_parent("so", "artifacts")?;
    g.set_parent("bin", "artifacts")?;
    g.add_edge("json", "so")?;
    let json = g.add_edge("json", "bin")?;
    let puml = g.add_edge("puml", "bin")?;
    let options = LayoutOptions::default()
        .direction(Direction::LeftToRight)
        .port_spacing(140.);
    let layout = g.layout_with(&options)?;
    let edge = &layout.edges[puml];
    let a = layout.nodes[edge.source].bounds;
    let b = layout.nodes[edge.target].bounds;
    let y = (a.y + b.bottom()) / 2.;
    assert_eq!(
        edge.points,
        [Point { x: a.right(), y }, Point { x: b.x, y }]
    );
    assert!(layout.edges[json].points.last().unwrap().y < y);
    assert!(layout.jumps.is_empty());
    Ok(())
}

#[test]
fn later_edges_can_use_space_freed_by_an_earlier_detour() -> Result<(), LayoutError> {
    for reversed in [false, true] {
        let mut g = Graph::new();
        pinned(&mut g, "a", 100., 0.)?;
        pinned(&mut g, "b", 200., 0.)?;
        g.add_group("worker")?;
        g.pin("worker", 68., 260.)?;
        for (name, x) in [("c", 0.), ("d", 100.), ("extra", 460.)] {
            pinned(&mut g, name, x, 0.)?;
            g.set_parent(name, "worker")?;
        }
        // The a-c detour crosses the proposed b-d line at x=240.
        let mut links = [("a", "c"), ("b", "d")];
        if reversed {
            links.reverse();
        }
        for (from, to) in links {
            g.add_edge(from, to)?;
        }
        let drawing = g.layout()?;
        assert_eq!(drawing, g.layout()?);
        assert_eq!(drawing.edges[0].points.len() > 2, reversed);
        assert_eq!(drawing.edges[1].points.len(), 2);
        assert!(drawing.jumps.is_empty());
    }
    Ok(())
}

#[test]
fn nested_boundaries_allow_only_the_endpoint_groups() -> Result<(), LayoutError> {
    let mut g = aligned()?;
    g.add_group("inner")?;
    g.set_parent("inner", "outer")?;
    g.set_parent("target", "inner")?;
    g.pin("inner", 0., 0.)?;
    // Compensate for the additional 24 units of padding on the target side.
    g.add_group("start")?;
    g.set_parent("source", "start")?;
    g.pin("start", 0., 0.)?;
    let clear = g.layout()?;
    let line = &clear.edges[0].points;
    assert_eq!(line.len(), 2);
    assert_eq!(line[0].x, line[1].x);

    // A group also blocks the line when its only node sits off to one side.
    let block = g.add_group("block")?;
    g.pin("block", 80., 140.)?;
    pinned(&mut g, "other", 130., 0.)?;
    g.set_parent("other", "block")?;
    let drawing = g.layout()?;
    let bounds = drawing.groups[block].bounds;
    assert!(bounds.crosses(line[0], line[1]));
    let other = drawing.nodes.last().unwrap().bounds;
    assert!(!other.crosses(line[0], line[1]));
    let path = &drawing.edges[0].points;
    assert!(path.len() > 2);
    assert!(path.windows(2).all(|p| !bounds.crosses(p[0], p[1])));
    Ok(())
}

#[test]
fn a_node_in_the_gap_keeps_the_original_detour() -> Result<(), LayoutError> {
    let mut g = aligned()?;
    pinned(&mut g, "block", 100., 125.)?;
    let drawing = g.layout()?;
    let path = &drawing.edges[0].points;
    let block = drawing.nodes.last().unwrap().bounds;
    assert!(block.crosses(path[0], *path.last().unwrap()));
    assert!(path.windows(2).all(|p| !block.crosses(p[0], p[1])));
    Ok(())
}

fn port(side: Side, offset: f64) -> Option<Port> {
    Some(Port { side, offset })
}

#[test]
fn fixed_ports_must_face_and_agree() -> Result<(), LayoutError> {
    let mut g = aligned()?;
    let bottom = port(Side::Bottom, 0.25);
    let top = port(Side::Top, 0.25);
    for (from, to) in [(bottom, top), (bottom, None), (None, top)] {
        g.set_ports(0, from, to)?;
        assert_eq!(
            g.layout()?.edges[0].points,
            [Point { x: 120., y: 40. }, Point { x: 120., y: 284. }]
        );
    }
    for (from, to) in [
        (bottom, port(Side::Top, 0.75)),
        (port(Side::Right, 0.5), top),
    ] {
        g.set_ports(0, from, to)?;
        let drawing = g.layout()?;
        let path = &drawing.edges[0].points;
        assert!(path.len() > 2);
        assert_eq!(path[0], from.unwrap().point(drawing.nodes[0].bounds));
        assert_eq!(
            *path.last().unwrap(),
            to.unwrap().point(drawing.nodes[1].bounds)
        );
    }
    Ok(())
}

#[test]
fn no_new_crossing_or_collinear_overlap_even_without_jumps() -> Result<(), LayoutError> {
    let mut g = aligned()?;
    g.set_ports(0, None, port(Side::Top, 0.25))?;
    // Moving the source from x=140 to x=120 would hit the other edge.
    let opt = LayoutOptions::default().line_jump(LineJump::None);
    let mut crossing = g.clone();
    pinned(&mut crossing, "left", 0., 125.)?;
    pinned(&mut crossing, "right", 130., 125.)?;
    crossing.resize("right", 8., 40.)?;
    crossing.add_edge("left", "right")?;

    pinned(&mut g, "above", 40., 90.)?;
    pinned(&mut g, "below", 40., 180.)?;
    let vertical = g.add_edge("above", "below")?;
    g.set_ports(vertical, port(Side::Bottom, 1.), port(Side::Top, 1.))?;
    for graph in [crossing, g] {
        let drawing = graph.layout_with(&opt)?;
        let path = &drawing.edges[0].points;
        assert_eq!(path[0].x, 140.);
        assert_eq!(path.last().unwrap().x, 120.);
        assert_eq!(path.len(), 6);
    }
    Ok(())
}

#[test]
fn nearby_contacts_respect_the_configured_spacing() -> Result<(), LayoutError> {
    let mut g = aligned()?;
    pinned(&mut g, "left", 0., 135.)?;
    let e = g.add_edge("source", "left")?;
    g.set_ports(e, port(Side::Bottom, 0.35), port(Side::Top, 0.5))?;
    let wide = g.layout()?;
    assert!(wide.edges[0].points.len() > 2);
    let close = g.layout_with(&LayoutOptions::default().port_spacing(12.))?;
    assert_eq!(close.edges[0].points.len(), 2);
    assert_eq!(close.edges[0].points[0].x - close.edges[e].points[0].x, 12.);
    Ok(())
}

#[test]
fn a_new_contact_reserves_space_for_later_edges() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    pinned(&mut g, "source", 100., 0.)?;
    g.add_group("targets")?;
    g.pin("targets", 68., 260.)?;
    for (name, x, y) in [("near", 36., 0.), ("far", 0., 180.), ("extra", 180., 0.)] {
        pinned(&mut g, name, x, y)?;
        g.set_parent(name, "targets")?;
    }
    g.resize("near", 8., 40.)?;
    let first = g.add_edge("source", "near")?;
    let second = g.add_edge("source", "far")?;
    g.set_ports(second, None, port(Side::Top, 0.625))?;

    // Moving the first contact to x=140 leaves ten units to the second line.
    for spacing in [10., 12.] {
        let drawing = g.layout_with(&LayoutOptions::default().port_spacing(spacing))?;
        let a = &drawing.edges[first].points;
        let b = &drawing.edges[second].points;
        assert_eq!(a.len(), 2);
        assert_eq!(a[0].x, 140.);
        assert_eq!(b.last().unwrap().x, 150.);
        assert_eq!(b.len() == 2, spacing == 10.);
        assert!(b[0].x - a[0].x >= spacing);
    }
    Ok(())
}

#[test]
fn shared_branches_and_parallel_lanes_keep_their_contacts() -> Result<(), LayoutError> {
    let mut g = aligned()?;
    g.add_edge("source", "extra")?;
    let shared = g.layout_view(&ViewSpec::new(), &LayoutOptions::default())?;
    assert!(shared.bundles.iter().any(|b| b.edges == [0, 1]));
    let edges = &shared.geometry.edges;
    assert_eq!(edges[0].points[..4], edges[1].points[..4]);

    let mut g = aligned()?;
    g.add_edge("source", "target")?;
    // The second boundary lane adds eight units of padding.
    g.resize("target", 64., 40.)?;
    for mode in [Bundling::Auto, Bundling::Off] {
        let options = LayoutOptions::default().bundling(mode).port_spacing(4.);
        let drawing = g.layout_with(&options)?;
        let a = &drawing.edges[0].points;
        let b = &drawing.edges[1].points;
        assert!(a.len() > 2 && b.len() > 2);
        assert_ne!(a.first(), b.first());
        assert_ne!(a.last(), b.last());
    }
    Ok(())
}
