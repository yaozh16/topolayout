//! Check that orthogonal routes meet nonrectangular outlines on every side.
use topolayout::render::{Arrowheads, NodeShape, Styles, Svg};
use topolayout::{Direction, Graph, LayoutOptions, Port, Side, TextConfig, TextLayout};

#[test]
fn arrows_touch_circle_and_diamond_boundaries_without_diagonal_segments() {
    for shape in [NodeShape::Circle, NodeShape::Diamond] {
        let text = TextLayout::measure("A node", &TextConfig::node()).unwrap();
        let size = shape.enclosing_size(text.size);
        for (direction, from, to) in [
            (Direction::LeftToRight, Side::Right, Side::Left),
            (Direction::RightToLeft, Side::Left, Side::Right),
            (Direction::TopToBottom, Side::Bottom, Side::Top),
            (Direction::BottomToTop, Side::Top, Side::Bottom),
        ] {
            let mut graph = Graph::new();
            graph.add_node("a", size.width, size.height).unwrap();
            graph.add_node("b", size.width, size.height).unwrap();
            let edge = graph.add_edge("a", "b").unwrap();
            graph
                .set_ports(
                    edge,
                    Some(Port {
                        side: from,
                        offset: 0.3,
                    }),
                    Some(Port {
                        side: to,
                        offset: 0.7,
                    }),
                )
                .unwrap();
            let layout = graph
                .layout_with(&LayoutOptions::default().direction(direction))
                .unwrap();
            let mut styles = Styles::default();
            styles.node(0).shape(shape).text_layout(text.clone());
            styles.node(1).shape(shape).text_layout(text.clone());
            styles.edge(0).arrows(Arrowheads::Both);
            let svg = Svg::new(&layout, &styles, |_| "A node", |_| "").to_string();
            let path = svg.lines().find(|l| l.contains("marker-start=")).unwrap();
            let d = path
                .split("d=\"")
                .nth(1)
                .unwrap()
                .split('"')
                .next()
                .unwrap();
            let start = d[1..].split_whitespace().next().unwrap();
            let end = d.rsplit_once('L').unwrap().1;
            for (id, point, original) in [
                (0, start, layout.edges[0].points[0]),
                (1, end, *layout.edges[0].points.last().unwrap()),
            ] {
                let (x, y) = point.split_once(',').unwrap();
                let (x, y): (f64, f64) = (x.parse().unwrap(), y.parse().unwrap());
                assert!(x == original.x || y == original.y);
                let bounds = layout.nodes[id].bounds;
                let u = (x - bounds.x - bounds.width / 2.).abs() / (bounds.width / 2.);
                let v = (y - bounds.y - bounds.height / 2.).abs() / (bounds.height / 2.);
                let distance = if shape == NodeShape::Circle {
                    u.hypot(v)
                } else {
                    u + v
                };
                assert!((distance - 1.).abs() < 1e-9, "{shape:?} {direction:?}");
            }
        }
    }
}
