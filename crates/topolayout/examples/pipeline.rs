//! Follow a failed canary deployment back to the build stage.
//! Run from the repository root with `cargo run --release --example pipeline`.
//! To draw the SVG, run `cargo run --release -p topolayout-render --example draw_pipeline`.
use topolayout::{Direction, EdgeLabel, Graph, LayoutError, LayoutOptions};

fn main() -> Result<(), LayoutError> {
    let mut graph = Graph::new();
    for name in [
        "Commit", "Build", "Lint", "Unit", "API", "Web", "E2E", "Scan", "Staging", "Canary", "Live",
    ] {
        let (width, height) = match name {
            "Commit" => (124., 50.),
            "Canary" => (116., 50.),
            "E2E" | "Scan" => (104., 76.),
            _ => (104., 50.),
        };
        graph.add_node(name, width, height)?;
    }

    // Tests and scans both depend on the API and web builds.
    graph.add_edge("Commit", "Build")?;
    graph.add_edge("Commit", "Lint")?;
    for job in ["API", "Web", "Unit"] {
        graph.add_edge("Build", job)?;
    }
    for build in ["API", "Web"] {
        graph.add_edge(build, "E2E")?;
        graph.add_edge(build, "Scan")?;
    }
    for check in ["Unit", "Lint", "Scan", "E2E"] {
        graph.add_edge(check, "Staging")?;
    }
    graph.add_edge("Staging", "Canary")?;
    graph.add_edge("Canary", "Live")?;

    // Keep the edge ID so the renderer can color the whole return path.
    let retry = graph.add_edge("Canary", "Build")?;
    graph.set_edge_label(retry, EdgeLabel::new(["retry build"]))?;
    let options = LayoutOptions::default()
        .direction(Direction::LeftToRight)
        .node_spacing(40.)
        .rank_spacing(56.)
        .edge_spacing(24.)
        .jump_radius(8.);
    let drawing = graph.layout_with(&options)?;
    println!("Retry: {:?}", drawing.edges[retry]);
    println!("Crossings: {:?}", drawing.jumps);
    Ok(())
}
