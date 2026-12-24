//! Run with cargo run --release -p topolayout-render --example draw_pipeline.
//! Writes pipeline.svg in the current directory.
use topolayout_render::{Diagram, Direction, Icon, IconPosition, LayoutOptions};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut diagram = Diagram::new();
    diagram.background("#f4f7fc");
    diagram.options = LayoutOptions::default()
        .direction(Direction::LeftToRight)
        .node_spacing(40.)
        .rank_spacing(56.)
        .edge_spacing(24.)
        .jump_radius(8.);
    let retry = "#ce481e";

    for name in [
        "Commit", "Build", "Lint", "Unit", "API", "Web", "E2E", "Scan", "Staging", "Canary", "Live",
    ] {
        let (width, height) = match name {
            "Commit" => (124., 50.),
            "Canary" => (116., 50.),
            "E2E" | "Scan" => (104., 76.),
            _ => (104., 50.),
        };
        let card = diagram.add_node(name, width, height)?;
        card.fill("#ffffff").stroke("#7995b9").color("#203d63");
        match name {
            "Commit" => card
                .icon(Icon::Commit)
                .fill("#182f54")
                .stroke("#a6daff")
                .color("#fff"),
            "Live" => card
                .icon(Icon::Live)
                .fill("#007965")
                .stroke("#98f4d6")
                .color("#fff"),
            "Build" | "Canary" => {
                let icon = if name == "Build" {
                    Icon::Build
                } else {
                    Icon::Canary
                };
                card.icon(icon)
                    .fill("#fff1e6")
                    .stroke(retry)
                    .color("#973d14")
            }
            "E2E" | "Scan" => {
                let icon = if name == "E2E" { Icon::E2e } else { Icon::Scan };
                card.icon(icon)
                    .icon_position(IconPosition::Top)
                    .stroke("#395e96")
            }
            "Staging" => card.fill("#e5e7ff").stroke("#7564c7").color("#49399c"),
            _ => card,
        };
    }

    // Let the engine place the stages, bends and crossing arcs.
    for (from, to) in [
        ("Commit", "Build"),
        ("Commit", "Lint"),
        ("Build", "API"),
        ("Build", "Web"),
        ("Build", "Unit"),
        ("API", "E2E"),
        ("API", "Scan"),
        ("Web", "E2E"),
        ("Web", "Scan"),
        ("Unit", "Staging"),
        ("Lint", "Staging"),
        ("Scan", "Staging"),
        ("E2E", "Staging"),
        ("Staging", "Canary"),
        ("Canary", "Live"),
    ] {
        let color = if to == "Live" { "#007d68" } else { "#506b90" };
        diagram.add_edge(from, to)?.stroke(color).stroke_width(2.7);
    }
    diagram
        .add_labeled_edge("Canary", "Build", "retry build")?
        .stroke(retry)
        .stroke_width(2.7)
        .fill("#ffe3d5")
        .color("#a0350d");
    diagram.save_svg("pipeline.svg")?;
    Ok(())
}
