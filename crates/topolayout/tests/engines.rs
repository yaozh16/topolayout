//! Reuse must preserve IDs and match a complete layout after edits.
use topolayout::*;

struct Diagonal;
impl LayoutAlgorithm for Diagonal {
    fn place(
        &self,
        _: &[Size],
        _: &[(NodeId, NodeId)],
        _: &LayoutOptions,
        out: &mut [Point],
    ) -> Result<(), LayoutError> {
        for (i, p) in out.iter_mut().enumerate() {
            p.x = i as f64 * 125.;
            p.y = p.x
        }
        Ok(())
    }
}
#[test]
fn placement_still_routes_links() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    g.add_node("a", 30., 30.)?;
    g.add_node("b", 30., 30.)?;
    g.add_edge("a", "b")?;
    let r = g.layout_using(&LayoutOptions::default(), &Diagonal)?;
    assert_eq!(r.nodes[1].bounds.x, 125.);
    assert!(r.edges[0].points.len() > 2);
    Ok(())
}
#[test]
fn reuse_and_repack() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    for name in ["a", "b", "c", "d"] {
        g.add_node(name, 100., 40.)?;
    }
    g.add_edge("a", "c")?;
    g.add_edge("b", "d")?;
    let mut cache = LayoutSession::new();
    let o = LayoutOptions::default();
    for hits in [0, 2] {
        assert_eq!(cache.layout(&g, &o)?, g.layout()?);
        assert_eq!(cache.reused_components(), hits)
    }
    g.resize("a", 180., 25.)?;
    assert_eq!(cache.layout(&g, &o)?, g.layout()?);
    assert_eq!(cache.reused_components(), 1);
    g.add_edge("c", "d")?;
    assert_eq!(cache.layout(&g, &o)?, g.layout()?);
    assert_eq!(cache.reused_components(), 0);
    let o = o.direction(Direction::RightToLeft);
    assert_eq!(cache.layout(&g, &o)?, g.layout_with(&o)?);
    assert_eq!(cache.reused_components(), 0);
    Ok(())
}

#[test]
fn shelves_match_session_layout() {
    let mut g = Graph::new();
    for i in 0..20 {
        g.add_node(i.to_string(), 96., 40.).unwrap();
    }
    let r = g.layout().unwrap();
    assert!(r.width < 20. * 96.);
    assert_eq!(
        r,
        LayoutSession::new()
            .layout(&g, &LayoutOptions::default())
            .unwrap()
    );
}

#[test]
fn restoring_auto_ports_restores_layout_and_cache() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    let a = g.add_node("a", 80., 42.)?;
    let b = g.add_node("b", 80., 42.)?;
    let e = g.add_edge_by_id(a, b)?;
    let baseline = g.layout()?;
    let mut session = LayoutSession::new();
    let opt = LayoutOptions::default();
    g.set_ports(
        e,
        Some(Port {
            side: Side::Right,
            offset: 0.5,
        }),
        None,
    )?;
    assert_ne!(session.layout(&g, &opt)?, baseline);
    g.set_ports(e, None, None)?;
    assert_eq!(session.layout(&g, &opt)?, baseline);
    assert_eq!(session.layout(&g, &opt)?, baseline);
    assert_eq!(session.reused_components(), 1);
    Ok(())
}

#[test]
fn overlarge_grid_does_not_emit_infinite_rectangles() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    g.add_node("huge", f64::MAX, 40.)?;
    g.pin("huge", f64::MAX, 0.)?;
    let o = LayoutOptions::default().algorithm(Algorithm::Grid { columns: 1 });
    assert_eq!(g.layout_with(&o), Err(LayoutError::NumericOverflow));
    Ok(())
}
