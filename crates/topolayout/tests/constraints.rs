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

#[test]
fn relative_order_reclaims_empty_space_and_routes_around_the_middle_node() -> Result<(), LayoutError>
{
    for (direction, along, across) in [
        (Direction::TopToBottom, Axis::Y, Axis::X),
        (Direction::LeftToRight, Axis::X, Axis::Y),
    ] {
        let mut g = graph();
        let skip = g.add_edge("a", "b")?;
        g.add_edge("a", "c")?;
        g.align(across, &["a", "b", "c"])?;
        g.order(along, &["b", "c", "a"])?;
        let options = LayoutOptions::default()
            .direction(direction)
            .edge_spacing(9.);
        let layout = g.layout_with(&options)?;
        let first = layout.nodes[1].bounds;
        assert_eq!((first.x, first.y), (0., 0.));

        // The bypass must clear the middle rectangle even at the canvas edge.
        let middle = layout.nodes[2].bounds;
        let gap = options.edge_spacing;
        let clearance = Rect {
            x: middle.x - gap,
            y: middle.y - gap,
            width: middle.width + 2. * gap,
            height: middle.height + 2. * gap,
        };
        let path = &layout.edges[skip].points;
        assert!(path.iter().all(|p| p.x >= 0. && p.y >= 0.));
        assert!(path.windows(2).all(|p| !clearance.crosses(p[0], p[1])));
    }
    Ok(())
}

#[test]
fn reordering_siblings_reclaims_the_vacated_row_or_column() -> Result<(), LayoutError> {
    for (direction, along, across) in [
        (Direction::TopToBottom, Axis::X, Axis::Y),
        (Direction::LeftToRight, Axis::Y, Axis::X),
    ] {
        let mut g = graph();
        g.add_node("d", 100., 40.)?;
        for source in ["a", "b", "c"] {
            g.add_edge(source, "d")?;
        }
        // Moving b behind c should close the gap between a and c.
        g.align(across, &["a", "b", "c", "d"])?;
        g.order(along, &["a", "c", "b", "d"])?;
        let opt = LayoutOptions::default().direction(direction);
        let drawing = g.layout_with(&opt)?;
        for pair in [0, 2, 1, 3].windows(2) {
            let a = drawing.nodes[pair[0]].bounds;
            let b = drawing.nodes[pair[1]].bounds;
            match along {
                Axis::X => assert_eq!((b.x - a.right(), b.y), (opt.node_spacing, a.y)),
                Axis::Y => assert_eq!((b.y - a.bottom(), b.x), (opt.rank_spacing, a.x)),
            }
        }

        // A label on b -> d can use the saved space in its new direction.
        let mut label = EdgeLabel::new(["result"]);
        let span = 90.;
        match along {
            Axis::X => label.size.width = span,
            Axis::Y => label.size.height = span,
        }
        g.set_edge_label(1, label)?;
        let labeled = g.layout_with(&opt)?;
        let b = labeled.nodes[1].bounds;
        let d = labeled.nodes[3].bounds;
        let gap = match along {
            Axis::X => d.x - b.right(),
            Axis::Y => d.y - b.bottom(),
        };
        assert_eq!(gap, span + 2. * opt.edge_label_end_gap);
    }
    Ok(())
}

// The long return edge goes around b and reaches a from the low-coordinate
// side of the shared face. Its contact must precede the short edge's contact.
fn return_path(horizontal: bool, reverse_order: bool) -> Result<Graph, LayoutError> {
    let mut g = Graph::new();
    for (i, name) in ["a", "b", "c"].into_iter().enumerate() {
        let along = i as f64 * 140.;
        if horizontal {
            g.add_node(name, 40., 100.)?;
            g.pin(name, along, 100.)?;
        } else {
            g.add_node(name, 100., 40.)?;
            g.pin(name, 100., along)?;
        }
    }
    let mut links = [("a", "b"), ("c", "a")];
    if reverse_order {
        links.reverse();
    }
    for (from, to) in links {
        g.add_edge(from, to)?;
    }
    Ok(g)
}

#[test]
fn automatic_ports_follow_the_detour_in_either_input_order() -> Result<(), LayoutError> {
    for horizontal in [false, true] {
        let g = return_path(horizontal, false)?;
        let drawing = g.layout()?;
        let reversed = return_path(horizontal, true)?.layout()?;
        assert!(drawing.jumps.is_empty());
        assert_eq!(drawing.nodes, reversed.nodes);
        for (edge, other) in drawing.edges.iter().zip(reversed.edges.iter().rev()) {
            assert_eq!(edge.points, other.points);
        }
        let plain = g.layout_with(&LayoutOptions::default().line_jump(LineJump::None))?;
        assert_eq!(drawing.edges, plain.edges);
    }
    Ok(())
}

#[test]
fn a_fixed_contact_stays_put_even_when_swapping_would_remove_a_crossing() -> Result<(), LayoutError>
{
    let mut g = return_path(false, false)?;
    let fixed = Port {
        side: Side::Bottom,
        offset: 0.25,
    };
    g.set_ports(0, Some(fixed), None)?;
    let drawing = g.layout()?;
    assert_eq!(
        drawing.edges[0].points[0],
        fixed.point(drawing.nodes[0].bounds)
    );
    assert_eq!(drawing.jumps.len(), 1);
    Ok(())
}

#[test]
fn swapping_ports_must_not_move_the_crossing_to_another_edge() -> Result<(), LayoutError> {
    let mut g = return_path(false, false)?;
    // A horizontal link crosses only the right-hand path from a to b.
    for (name, x) in [("left", 150.), ("right", 220.)] {
        g.add_node(name, 8., 8.)?;
        g.pin(name, x, 80.)?;
    }
    let link = g.add_edge("left", "right")?;
    let drawing = g.layout()?;
    assert_eq!(drawing.jumps.len(), 1);
    assert!(drawing.jumps[0].center.y < drawing.edges[link].points[0].y);
    Ok(())
}
