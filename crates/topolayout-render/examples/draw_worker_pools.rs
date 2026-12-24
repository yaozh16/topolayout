//! Run with cargo run --release -p topolayout-render --example draw_worker_pools.
//! Writes worker-pools.svg in the current directory.
use topolayout_render::{Axis, Diagram, Direction, LayoutOptions, Size, ViewSpec};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut diagram = Diagram::new();
    diagram.background("#f6f8fc");
    diagram.options = LayoutOptions::default()
        .direction(Direction::LeftToRight)
        .rank_spacing(68.)
        .node_spacing(8.);

    // Two sibling groups share one drawing. Constraints keep their frames aligned.
    let panels = ["12 workers", "3 pools"];
    for group in panels {
        diagram
            .add_group(group)?
            .fill("#fff")
            .stroke("#ccd9e9")
            .color("#1b3353");
    }
    diagram.order(Axis::X, &panels)?;
    diagram.align(Axis::Y, &panels)?;
    diagram.equal_group_size(&panels)?;

    let pools = [
        ("Pool A", "#0c786c", "#e1f7f0"),
        ("Pool B", "#375ec3", "#e6efff"),
        ("Pool C", "#8446b0", "#f4eaff"),
    ];
    let size = Size {
        width: 132.,
        height: 136.,
    };
    let mut spec = ViewSpec::new();
    let mut pool_styles = Vec::new();

    // The two copies have distinct IDs but display the same worker names.
    for (group, prefix, aggregate) in [(panels[0], "left-", false), (panels[1], "", true)] {
        let queue = format!("{prefix}Queue");
        let store = format!("{prefix}Store");
        for (id, label) in [(&queue, "Queue"), (&store, "Store")] {
            diagram
                .add_labeled_node(id, 93., 48., label)?
                .fill("#1b3353")
                .stroke("#1b3353")
                .color("#fff");
            diagram.set_parent(id, group)?;
        }
        for (i, (pool, ink, fill)) in pools.into_iter().enumerate() {
            let mut members = Vec::new();
            for n in 1..=4 {
                let label = format!("W{:02}", 4 * i + n);
                let worker = format!("{prefix}{label}");
                diagram
                    .add_labeled_node(&worker, 68., 28., label)?
                    .fill(fill)
                    .stroke(ink)
                    .color(ink);
                diagram.set_parent(&worker, group)?;
                let line = if aggregate { ink } else { "#5c7190" };
                diagram
                    .add_edge(&queue, &worker)?
                    .stroke(line)
                    .stroke_width(2.4);
                diagram
                    .add_edge(&worker, &store)?
                    .stroke(line)
                    .stroke_width(2.4);
                members.push(diagram.as_graph().node_id(&worker).unwrap());
            }
            if aggregate {
                spec.aggregate(pool, &members, size)?;
                pool_styles.push((members[0], ink, fill));
            }
        }
    }

    let mut view = diagram.view(&spec)?;
    view.show_members(true);
    for (member, ink, fill) in pool_styles {
        let pool = view.layout().origins.node_map[member];
        view.styles.node(pool).fill(fill).stroke(ink).color(ink);
    }
    view.save_svg("worker-pools.svg")?;
    Ok(())
}
