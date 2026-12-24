//! Physical containment and logical membership are independent.
use topolayout::*;

#[test]
fn overlapping_sets_and_markers() -> Result<(), LayoutError> {
    let mut graph = Graph::new();
    for i in 0..5 {
        graph.add_node(i.to_string(), 80., 36.)?;
    }
    graph.pin("0", 0., 0.)?;
    graph.pin("1", 140., 0.)?;
    graph.pin("2", 280., 0.)?;
    let original = graph.layout()?;
    let mut view = ViewSpec::new();
    let a = view.add_membership("a", &[0, 2, 2])?;
    view.add_membership("b", &[2, 3])?;
    let result = graph.layout_view(&view, &LayoutOptions::default())?;
    assert_eq!(result.regions[a].members, [0, 2]);
    assert_eq!(result.regions[a].areas.len(), 2);
    assert!(
        result.regions[a]
            .areas
            .iter()
            .all(|r| !r.overlaps(result.geometry.nodes[1].bounds))
    );
    assert_eq!(result.geometry.nodes.len(), 5);
    view.add_membership("c", &[2, 4])?;
    let result = graph.layout_view(&view, &LayoutOptions::default())?;
    assert_eq!(result.geometry.nodes.len(), 8);
    assert_eq!(result.geometry.edges.len(), 6);
    assert!(
        result
            .regions
            .iter()
            .all(|r| r.anchor.is_some() && r.areas.is_empty())
    );
    assert_eq!(original, graph.layout()?);
    Ok(())
}

#[test]
fn shared_node_and_boundary_trunk() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    let outer = g.add_group("outer")?;
    for name in ["west", "east"] {
        g.add_group(name)?;
        g.set_parent(name, "outer")?;
    }
    let a = g.add_node("a", 80., 40.)?;
    g.set_parent("a", "west")?;
    let shared = g.add_node("shared", 80., 40.)?;
    for i in 0..8 {
        let b = g.add_node(i.to_string(), 80., 40.)?;
        g.set_parent(&i.to_string(), "east")?;
        g.add_edge_by_id(a, b)?;
    }
    let first_in_east = g.node_id("0").unwrap();
    g.place_shared(shared, &[a, first_in_east])?;
    g.add_edge_by_id(shared, a)?;
    let r = g.layout()?;
    let b = r.nodes[shared].bounds;
    assert!(r.groups[outer].bounds.contains(Point { x: b.x, y: b.y }));
    assert!(r.groups[1..].iter().all(|group| !group.bounds.overlaps(b)));
    assert!(
        r.edges[..8]
            .iter()
            .all(|e| e.points[0] == r.edges[0].points[0])
    );
    for e in &r.edges {
        for p in e.points.windows(2) {
            assert!(r.nodes.iter().all(|n| !n.bounds.crosses(p[0], p[1])));
        }
    }
    Ok(())
}

#[test]
fn reversible_aggregation_preserves_direction_class_and_ports() -> Result<(), LayoutError> {
    let mut graph = Graph::new();
    for i in 0..4 {
        graph.add_node(i.to_string(), 80., 36.)?;
    }
    for (a, b) in [
        (0, 1),
        (0, 2),
        (0, 1),
        (2, 0),
        (1, 2),
        (2, 2),
        (0, 1),
        (3, 3),
    ] {
        graph.add_edge_by_id(a, b)?;
    }
    graph.set_ports(
        6,
        Some(Port {
            side: Side::Bottom,
            offset: 0.25,
        }),
        None,
    )?;
    let original = graph.layout()?;
    let mut v = ViewSpec::new();
    v.set_edge_class(2, "signal");
    v.aggregate(
        "pair",
        &[1, 2],
        Size {
            width: 115.,
            height: 40.,
        },
    )?;
    v.add_membership("set", &[1, 2])?;
    let folded = graph.layout_view(&v, &LayoutOptions::default())?;
    let m = &folded.origins;
    assert_eq!(m.node_map, [0, 1, 1, 2]);
    assert_eq!(m.nodes[1], [1, 2]);
    assert_eq!(
        m.edges,
        vec![vec![0, 1], vec![2], vec![3], vec![6], vec![7]]
    );
    assert_eq!(m.internal_edges[1], [4, 5]);
    assert_eq!(m.edge_map[5], EdgeTarget::Internal(1));
    assert_eq!(folded.regions[0].members, [1]);
    assert_eq!(folded.geometry.edges[2].source, 1);
    assert_eq!(graph.layout()?, original);
    v.expand_aggregate("pair");
    let expanded = graph.layout_view(&v, &LayoutOptions::default())?;
    assert_eq!(expanded.geometry.edges.len(), 8);
    assert_eq!(expanded.origins.node_map, [0, 1, 2, 3]);
    Ok(())
}

#[test]
fn collapse_outer_group_before_inner() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    let inner = g.add_group("inner")?;
    let outer = g.add_group("outer")?;
    g.set_parent("inner", "outer")?;
    for s in ["a", "b", "c"] {
        g.add_node(s, 70., 40.)?;
    }
    g.set_parent("a", "inner")?;
    g.set_parent("b", "outer")?;
    g.add_edge("a", "b")?;
    g.add_edge("b", "c")?;
    g.pin("outer", 80., 100.)?;
    let mut spec = ViewSpec::new();
    spec.collapse_group(inner)?;
    spec.collapse_group(outer)?;
    let v = g.layout_view(&spec, &LayoutOptions::default())?;
    assert_eq!(v.geometry.nodes[0].bounds.x, 80.);
    assert_eq!(v.origins.collapsed_groups[0], [inner, outer]);
    assert_eq!(v.origins.internal_edges[0], [0]);
    assert_eq!(v.origins.nodes[0], [0, 1]);
    spec.expand_group(outer);
    let v = g.layout_view(&spec, &LayoutOptions::default())?;
    assert_eq!(v.origins.groups, [outer]);
    assert_eq!(v.origins.collapsed_groups[0], [inner]);
    assert_eq!(v.geometry.edges.len(), 2);
    spec.expand_group(inner);
    assert_eq!(
        g.layout_view(&spec, &LayoutOptions::default())?.geometry,
        g.layout()?
    );
    spec.aggregate(
        "pair",
        &[0, 1],
        Size {
            width: 100.,
            height: 40.,
        },
    )?;
    assert_eq!(
        g.layout_view(&spec, &LayoutOptions::default()),
        Err(LayoutError::InvalidAggregate)
    );
    Ok(())
}

#[test]
fn bundles_report_visible_paths() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    for i in 0..9 {
        g.add_node(i.to_string(), 96., 40.)?;
    }
    for i in 1..9 {
        g.add_edge_by_id(0, i)?;
    }
    let spec = ViewSpec::new();
    let r = g.layout_view(&spec, &LayoutOptions::default())?;
    assert_eq!(r.geometry, g.layout()?);
    assert!(r.bundles.iter().any(|s| s.edges.len() == 8));
    for b in r.bundles {
        assert!(b.edges.len() >= 2);
        for id in b.edges {
            assert!(r.geometry.edges[id].points.windows(2).any(|p| {
                [b.start, b.end].iter().all(|pt| {
                    pt.x >= p[0].x.min(p[1].x)
                        && pt.x <= p[0].x.max(p[1].x)
                        && pt.y >= p[0].y.min(p[1].y)
                        && pt.y <= p[0].y.max(p[1].y)
                })
            }))
        }
    }
    let opt = LayoutOptions::default().bundling(Bundling::Off);
    assert!(g.layout_view(&spec, &opt)?.bundles.is_empty());
    Ok(())
}
