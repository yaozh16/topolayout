//! Draw the same diagram as examples/input-json/26-styled.json.
use topolayout_render::{Diagram, Icon};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut graph = Diagram::new();
    graph
        .add_group("NUMA 0")?
        .fill("#f4f8fc")
        .stroke("#88a4bf")
        .color("#314f71");
    graph
        .add_node("CPU 0", 132., 48.)?
        .icon(Icon::Cpu)
        .fill("#153f4b")
        .stroke("#5be5d0")
        .color("#ffffff");
    graph.set_parent("CPU 0", "NUMA 0")?;

    for (gpu, accent) in [("GPU 0", "#007e73"), ("GPU 1", "#7351b5")] {
        graph.node(gpu)?.icon(Icon::Gpu).fill("#fff").stroke(accent);
        graph.set_parent(gpu, "NUMA 0")?;
        graph
            .add_edge("CPU 0", gpu)?
            .stroke(accent)
            .stroke_width(2.);
    }
    graph.save_svg("hardware.svg")?;
    Ok(())
}
