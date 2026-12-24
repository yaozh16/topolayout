//! Check constrained geometry, including cross-scope ports.
use topolayout::*;
fn graph() -> Graph {
    let mut g = Graph::new();
    for n in ["a", "b", "c"] {
        g.add_node(n, 100., 40.).unwrap();
    }
    g
}
#[test]
fn pinned_order_and_port() -> Result<(), LayoutError> {
    let mut g = graph();
    g.pin("a", 50., 70.)?;
    g.order(Axis::X, &["a", "b", "c"])?;
    g.align(Axis::Y, &["a", "b", "c"])?;
    g.add_edge("a", "c")?;
    g.set_ports(
        0,
        Some(Port {
            side: Side::Right,
            offset: 0.25,
        }),
        Some(Port {
            side: Side::Left,
            offset: 0.75,
        }),
    )?;
    let r = g.layout()?;
    assert_eq!(r.edges[0].points[0], Point { x: 150., y: 80. });
    assert!(r.nodes.iter().all(|n| n.bounds.y == 70.));
    assert!(
        r.nodes
            .windows(2)
            .all(|p| p[0].bounds.right() < p[1].bounds.x)
    );
    for p in r.edges[0].points.windows(2) {
        assert!(!r.nodes[1].bounds.crosses(p[0], p[1]))
    }
    g.order(Axis::X, &["b", "a"])?;
    assert_eq!(g.layout(), Err(LayoutError::ConstraintConflict));
    Ok(())
}
#[test]
fn grid_and_group_constraints() -> Result<(), LayoutError> {
    let mut g = graph();
    let opt = LayoutOptions::default().algorithm(Algorithm::Grid { columns: 2 });
    let r = g.layout_with(&opt)?;
    assert_eq!(r.nodes[0].bounds.x, r.nodes[2].bounds.x);
    assert_eq!(r.nodes[0].bounds.y, r.nodes[1].bounds.y);
    g.add_group("A")?;
    g.add_group("B")?;
    g.set_parent("a", "A")?;
    g.set_parent("b", "B")?;
    g.order(Axis::X, &["B", "A"])?;
    g.add_edge("a", "b")?;
    let port = Port {
        side: Side::Bottom,
        offset: 0.25,
    };
    g.set_ports(0, Some(port), None)?;
    let r = g.layout()?;
    assert!(r.groups[0].bounds.x > r.groups[1].bounds.right());
    assert_eq!(r.edges[0].points[0], port.point(r.nodes[0].bounds));
    Ok(())
}
