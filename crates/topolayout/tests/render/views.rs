//! Exercise member detail on aggregate and collapsed nodes without changing routing.
use topolayout::render::{Diagram, Icon, LayoutError, Size, ViewSpec};

const POOL: Size = Size {
    width: 132.,
    height: 112.,
};

#[test]
fn aggregate_detail_preserves_the_original_projection() -> Result<(), LayoutError> {
    let mut diagram = Diagram::new();
    diagram.node("Queue")?.fill("#112233");
    let mut ids = Vec::new();
    for name in ["W01", "W02", "W03", "W04"] {
        diagram.node(name)?.stroke("#058");
        ids.push(diagram.as_graph().node_id(name).unwrap());
        diagram.add_edge("Queue", name)?.stroke("#187");
    }
    diagram.add_edge("W01", "W02")?;
    let mut spec = ViewSpec::new();
    spec.aggregate("Pool A", &ids, POOL)?;
    let mut view = diagram.view(&spec)?;
    let before = view.layout().clone();
    let pool = before.origins.node_map[ids[0]];
    assert_eq!(before.origins.nodes[pool], ids);
    assert_eq!(before.origins.edges, [vec![0, 1, 2, 3]]);
    assert_eq!(before.origins.internal_edges[pool], [4]);
    let compact = view.svg()?;
    assert!(compact.contains(">Pool A</text>"));
    assert!(!compact.contains("W01"));
    let detailed = view.show_members(true).svg()?;
    for name in ["Queue", "Pool A", "W01", "W02", "W03", "W04"] {
        assert_eq!(detailed.matches(&format!(">{name}</text>")).count(), 1);
    }
    assert_eq!(detailed.matches("marker-end=").count(), 1);
    assert!(detailed.contains("url(#arrow-187)"));
    assert_eq!(detailed.matches(r##"stroke="#058""##).count(), 4);
    assert_eq!(view.layout(), &before);
    assert_eq!(compact, view.show_members(false).svg()?);
    assert_eq!(diagram.view(&spec)?.svg()?, compact);
    Ok(())
}

#[test]
fn collapsed_groups_use_original_nodes_even_for_nested_or_single_children()
-> Result<(), LayoutError> {
    let mut diagram = Diagram::new();
    diagram.node("Outside")?.icon(Icon::User);
    diagram.add_group("Outer")?.stroke("#123456");
    diagram.add_group("Inner")?;
    diagram.set_parent("Inner", "Outer")?;
    diagram.node("A & B")?.icon(Icon::Cpu);
    diagram.set_parent("A & B", "Inner")?;
    diagram.add_edge("Outside", "A & B")?;
    let mut spec = ViewSpec::new();
    let group = diagram.as_graph().group_id("Outer").unwrap();
    spec.collapse_with_size(group, POOL)?;
    let mut view = diagram.view(&spec)?;
    let compact = view.svg()?;
    assert!(!compact.contains("A &amp; B"));
    assert!(compact.contains(r##"stroke="#123456""##));
    let detailed = view.show_members(true).svg()?;
    assert_eq!(detailed.matches(">A &amp; B</text>").count(), 1);
    assert_eq!(detailed.matches(r#"data-icon="cpu""#).count(), 1);
    assert_eq!(detailed.matches(r#"data-icon="user""#).count(), 1);
    assert!(!detailed.contains(">Inner</text>"));
    assert!(detailed.contains("Outside → Outer"));
    assert_eq!(
        view.layout(),
        &diagram.as_graph().layout_view(&spec, &diagram.options)?
    );
    Ok(())
}

#[test]
fn singleton_aggregate_and_ordinary_nodes_remain_distinct() -> Result<(), LayoutError> {
    let mut diagram = Diagram::new();
    diagram.node("worker")?;
    diagram.node("store")?;
    let mut spec = ViewSpec::new();
    spec.aggregate("Pool", &[0], POOL)?;
    let svg = diagram.view(&spec)?.show_members(true).svg()?;
    for label in ["Pool", "worker", "store"] {
        assert_eq!(svg.matches(&format!(">{label}</text>")).count(), 1);
    }
    Ok(())
}

#[test]
fn a_named_override_takes_precedence_over_the_view_default() -> Result<(), LayoutError> {
    let mut diagram = Diagram::new();
    diagram.node("W01")?;
    diagram.node("W02")?;
    diagram.add_group("Storage")?;
    diagram.node("db")?;
    diagram.set_parent("db", "Storage")?;
    diagram.add_edge("W01", "db")?;
    diagram.add_edge("W02", "db")?;
    let mut spec = ViewSpec::new();
    spec.aggregate("Pool A", &[0, 1], POOL)?;
    spec.collapse_with_size(diagram.as_graph().group_id("Storage").unwrap(), POOL)?;
    let mut view = diagram.view(&spec)?;
    let original = view.layout().clone();
    let pool_only = view.show_members_for("Pool A", true).svg()?;
    assert!(pool_only.contains(">W01</text>") && !pool_only.contains(">db</text>"));
    let storage_only = view
        .show_members_for("Pool A", false)
        .show_members(true)
        .svg()?;
    assert!(!storage_only.contains(">W01</text>") && storage_only.contains(">db</text>"));
    view.show_members_for("Storage", false)
        .show_members_for("Pool A", true);
    assert_eq!(view.svg()?, pool_only);
    assert_eq!(view.layout(), &original);
    Ok(())
}
