//! Draw one queue at two levels of detail and recover original edge IDs.
//! Run from the repository root with `cargo run --release --example worker_pools`.
//! To draw the SVG, run `cargo run --release -p topolayout-render --example draw_worker_pools`.
use topolayout::{Direction, Graph, LayoutError, LayoutOptions, Size, ViewSpec};

fn main() -> Result<(), LayoutError> {
    let mut graph = Graph::new();
    let queue = graph.add_node("Queue", 93., 48.)?;
    let mut workers = Vec::new();
    for i in 1..=12 {
        workers.push(graph.add_node(format!("W{i:02}"), 68., 28.)?);
    }
    let store = graph.add_node("Store", 93., 48.)?;
    for &worker in &workers {
        graph.add_edge_by_id(queue, worker)?;
        graph.add_edge_by_id(worker, store)?;
    }

    // Reuse the same graph, direction and spacing.
    let options = LayoutOptions::default()
        .direction(Direction::LeftToRight)
        .rank_spacing(68.)
        .node_spacing(8.);
    let detail = graph.layout_with(&options)?;

    // Combine four workers per pool without changing the original graph.
    let mut view = ViewSpec::new();
    let size = Size {
        width: 132.,
        height: 136.,
    };
    for (pool, members) in ["Pool A", "Pool B", "Pool C"]
        .into_iter()
        .zip(workers.chunks(4))
    {
        view.aggregate(pool, members, size)?;
    }
    let summary = graph.layout_view(&view, &options)?;
    println!(
        "{} paths → {} paths",
        detail.edges.len(),
        summary.geometry.edges.len()
    );
    // Each arrow on the right represents four of the paths on the left.
    for (id, originals) in summary.origins.edges.iter().enumerate() {
        println!("Link {id} represents {originals:?}");
    }
    Ok(())
}
