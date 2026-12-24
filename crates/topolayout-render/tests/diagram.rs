//! Exercise the Rust drawing API with auto-sized nodes and an existing layout.
use topolayout::{Graph, LayoutError};
use topolayout_render::{Diagram, Icon, Styles, Svg};

#[test]
fn styles_follow_their_items_without_changing_layout() -> Result<(), LayoutError> {
    let mut graph = Diagram::new();
    graph.add_group("Host & GPU")?.fill("#123456");
    graph.add_node("CPU <0>", 132., 48.)?.icon(Icon::Cpu);
    graph.node("A long accelerator name")?.icon(Icon::Gpu);
    graph.set_parent("CPU <0>", "Host & GPU")?;
    graph
        .add_edge("CPU <0>", "A long accelerator name")?
        .stroke("#f90");
    graph
        .add_edge("CPU <0>", "A long accelerator name")?
        .stroke("#0a7");
    let layout = graph.layout()?;
    assert_eq!(layout.nodes[0].bounds.width, 132.);
    assert!(layout.nodes[1].bounds.width > 132.);
    let svg = graph.svg()?;
    assert!(svg.contains("Host &amp; GPU"));
    assert!(svg.contains("CPU &lt;0&gt;"));
    assert_eq!(svg.matches("data-icon=").count(), 2);
    assert_eq!(svg.matches("url(#arrow-f90)").count(), 1);
    assert_eq!(svg.matches("url(#arrow-0a7)").count(), 1);
    assert_eq!(svg, graph.svg()?);
    Ok(())
}

#[test]
fn built_in_symbols_can_be_used_on_existing_geometry() -> Result<(), LayoutError> {
    let mut graph = Graph::new();
    let mut styles = Styles::default();
    for icon in Icon::ALL {
        let id = graph.add_node(icon.name(), 120., 50.)?;
        styles.node(id).icon(*icon);
    }
    let geometry = graph.layout()?;
    let svg = Svg::new(&geometry, &styles, |i| Icon::ALL[i].name(), |_| "").to_string();
    for icon in Icon::ALL {
        assert!(svg.contains(&format!(r#"data-icon="{}""#, icon.name())));
        assert!(svg.contains(&format!(r#"d="{}""#, icon.path())));
    }
    Ok(())
}

#[test]
fn two_drawings_share_a_canvas_and_one_marker_per_color() -> Result<(), Box<dyn std::error::Error>>
{
    use topolayout_render::Canvas;
    let mut diagram = Diagram::new();
    diagram.background("#152537");
    diagram.node("Build")?;
    diagram.node("Test")?;
    diagram
        .add_labeled_edge("Build", "Test", "run <all>")?
        .stroke("#abc")
        .fill("#ffe1ce")
        .color("#672");
    let layout = diagram.layout()?;
    assert_eq!(layout.edges[0].label.as_ref().unwrap().text, ["run <all>"]);
    let svg = diagram.svg()?;
    assert!(svg.contains(r##"fill="#152537""##));
    assert!(svg.contains(r##"fill="#ffe1ce""##));
    assert!(svg.contains(r##"fill="#672" xml:space="preserve">run &lt;all&gt;"##));
    let mut canvas = Canvas::new(600., 400.);
    canvas.background("#f0f0ff");
    let layer = diagram.drawing(&layout);
    layer.draw_into(&mut canvas, 20., 30.)?;
    layer.draw_into(&mut canvas, 320., 30.)?;
    let svg = canvas.to_string();
    assert_eq!(svg.matches("<svg ").count(), 1);
    assert_eq!(svg.matches(r#"id="arrow-abc""#).count(), 1);
    assert_eq!(svg.matches("url(#arrow-abc)").count(), 2);
    assert!(svg.contains("translate(20 30)") && svg.contains("translate(320 30)"));
    assert!(svg.contains("#f0f0ff") && !svg.contains("#152537"));
    Ok(())
}

#[test]
fn icons_can_move_around_the_label_without_resizing_the_node() -> Result<(), LayoutError> {
    use topolayout_render::IconPosition::{Bottom, Left, Right, Top};
    for position in [Left, Right, Top, Bottom] {
        let mut diagram = Diagram::new();
        diagram
            .add_node("A", 100., 80.)?
            .icon(Icon::Scan)
            .icon_position(position);
        let rect = diagram.layout()?.nodes[0].bounds;
        assert_eq!((rect.width, rect.height), (100., 80.));
        let svg = diagram.svg()?;
        let icon = svg
            .split_once(r#"data-icon="scan" transform="translate("#)
            .unwrap()
            .1;
        let (x, y) = icon.split_once(')').unwrap().0.split_once(' ').unwrap();
        let (x, y) = (x.parse::<f64>().unwrap(), y.parse::<f64>().unwrap());
        assert!(match position {
            Left => x < 40. && y == 30.,
            Right => x > 40. && y == 30.,
            Top => x == 40. && y < 30.,
            Bottom => x == 40. && y > 30.,
        });
    }
    Ok(())
}
