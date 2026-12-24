//! Place two NUMA domains and inspect both directions of the network link.
//! Run from the repository root with `cargo run --release --example gpu_server`.
//! To draw the SVG, run `cargo run --release -p topolayout-render --example draw_gpu_server`.
use topolayout::{Graph, LayoutError, LayoutOptions};

fn main() -> Result<(), LayoutError> {
    let mut graph = Graph::new();
    for side in 0..2 {
        let domain = format!("NUMA {side}");
        let cpu = format!("CPU {side}");
        graph.add_group(&domain)?;
        graph.add_node(&cpu, 132., 48.)?;
        graph.set_parent(&cpu, &domain)?;

        // Each CPU drives two PCIe switches with two devices each.
        for port in 0..2 {
            let switch = format!("PCIe {}", 2 * side + port);
            graph.add_node(&switch, 122., 42.)?;
            graph.set_parent(&switch, &domain)?;
            graph.add_edge(&cpu, &switch)?;
        }
        for slot in 0..4 {
            let name = if slot == 3 {
                format!("NIC {side}")
            } else {
                format!("GPU {}", 3 * side + slot)
            };
            graph.add_node(&name, 100., 44.)?;
            graph.set_parent(&name, &domain)?;
            graph.add_edge(&format!("PCIe {}", 2 * side + slot / 2), &name)?;
        }
    }

    // Shared endpoints live outside the NUMA groups.
    graph.add_node("Scheduler", 158., 46.)?;
    graph.add_node("Fabric", 156., 46.)?;
    for side in 0..2 {
        graph.add_edge("Scheduler", &format!("CPU {side}"))?;
        graph.add_edge(&format!("NIC {side}"), "Fabric")?;
    }
    // The two edges use separate ports. The layout picks their positions.
    let forward = graph.add_edge("NIC 0", "NIC 1")?;
    let reverse = graph.add_edge("NIC 1", "NIC 0")?;

    let options = LayoutOptions::default()
        .rank_spacing(46.)
        .node_spacing(24.)
        .edge_spacing(22.);
    let drawing = graph.layout_with(&options)?;
    println!("Domains: {:?}", drawing.groups);
    for edge in [forward, reverse] {
        println!("Link: {:?}", drawing.edges[edge].points);
    }
    Ok(())
}
