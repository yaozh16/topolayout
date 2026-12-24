//! Run with cargo run --release -p topolayout-render --example draw_gpu_server.
//! Writes gpu-server.svg in the current directory.
use topolayout_render::{Diagram, Icon, LayoutOptions, Style};

fn device(style: &mut Style, icon: Icon, fill: &str, line: &str) {
    style.icon(icon).fill(fill).stroke(line).color("#f4fbff");
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut diagram = Diagram::new();
    diagram.background("#0c192c");
    diagram.options = LayoutOptions::default()
        .rank_spacing(46.)
        .node_spacing(24.)
        .edge_spacing(22.);
    let network = "#ffc77a";
    let domains = [
        ("#5be5d0", "#102e39", "#153f4b"),
        ("#b4a2ff", "#242644", "#34335e"),
    ];

    // Both domains use the same topology. Only membership and color differ.
    for (side, (line, frame, fill)) in domains.into_iter().enumerate() {
        let domain = format!("NUMA {side}");
        let cpu = format!("CPU {side}");
        diagram.add_group(&domain)?.fill(frame).stroke(line);
        device(diagram.add_node(&cpu, 132., 48.)?, Icon::Cpu, fill, line);
        diagram.set_parent(&cpu, &domain)?;
        for port in 0..2 {
            let switch = format!("PCIe {}", 2 * side + port);
            device(
                diagram.add_node(&switch, 122., 42.)?,
                Icon::Pcie,
                fill,
                line,
            );
            diagram.set_parent(&switch, &domain)?;
            diagram
                .add_edge(&cpu, &switch)?
                .stroke(line)
                .stroke_width(2.4);
        }
        for slot in 0..4 {
            let (name, icon, bg, ink) = if slot == 3 {
                (format!("NIC {side}"), Icon::Nic, "#3a2e28", network)
            } else {
                (format!("GPU {}", 3 * side + slot), Icon::Gpu, fill, line)
            };
            device(diagram.add_node(&name, 100., 44.)?, icon, bg, ink);
            diagram.set_parent(&name, &domain)?;
            let switch = format!("PCIe {}", 2 * side + slot / 2);
            diagram
                .add_edge(&switch, &name)?
                .stroke(line)
                .stroke_width(2.4);
        }
    }

    device(
        diagram.add_node("Scheduler", 158., 46.)?,
        Icon::Scheduler,
        "#1b3956",
        "#a6daff",
    );
    device(
        diagram.add_node("Fabric", 156., 46.)?,
        Icon::Fabric,
        "#3a2e28",
        network,
    );
    for (side, (line, _, _)) in domains.into_iter().enumerate() {
        diagram
            .add_edge("Scheduler", &format!("CPU {side}"))?
            .stroke(line)
            .stroke_width(2.4);
        diagram
            .add_edge(&format!("NIC {side}"), "Fabric")?
            .stroke(network)
            .stroke_width(2.4);
    }
    for (a, b) in [("NIC 0", "NIC 1"), ("NIC 1", "NIC 0")] {
        diagram.add_edge(a, b)?.stroke(network).stroke_width(2.4);
    }

    diagram.save_svg("gpu-server.svg")?;
    Ok(())
}
