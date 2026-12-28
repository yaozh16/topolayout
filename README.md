# [![topolayout · Graph layout for Rust](https://raw.githubusercontent.com/yaozh16/topolayout/main/docs/assets/topolayout.svg)](#quick-start)

<p align="center">
  <strong>topolayout</strong> is a zero-dependency Rust library for directed graphs.<br>
  Get node positions and orthogonal paths. Add the Rust renderer to export SVG and PNG images.
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="https://github.com/yaozh16/topolayout/blob/main/docs/guide.md">Guide</a> ·
  <a href="#examples">Examples</a> ·
  <a href="https://github.com/yaozh16/topolayout/blob/main/docs/gallery.md">Gallery</a> ·
  <a href="https://github.com/yaozh16/topolayout/blob/main/docs/benchmarks.md">Benchmarks</a>
</p>

## Examples

Click a diagram to open its Rust `Diagram` example. The CLI draws the same SVG from the linked JSON. For coordinates and routes alone, open the layout example.

### A six-GPU server without fixed coordinates

The NICs line up across NUMA domains, with one port per direction. [Draw the SVG](https://github.com/yaozh16/topolayout/blob/main/crates/topolayout-render/examples/draw_gpu_server.rs), inspect the [layout only](https://github.com/yaozh16/topolayout/blob/main/crates/topolayout/examples/gpu_server.rs) or try the [JSON input](https://github.com/yaozh16/topolayout/blob/main/examples/input-json/23-gpu-server.json).

[![Two NUMA domains with three GPUs each and a two-way link between NIC 0 and NIC 1](https://raw.githubusercontent.com/yaozh16/topolayout/main/examples/output-svg/23-gpu-server.json.svg)](https://github.com/yaozh16/topolayout/blob/main/crates/topolayout-render/examples/draw_gpu_server.rs)

### Trace a failed deployment back to the build

Follow the orange retry path from Canary to Build. Arcs mark crossings. [Draw the SVG](https://github.com/yaozh16/topolayout/blob/main/crates/topolayout-render/examples/draw_pipeline.rs), inspect the [layout only](https://github.com/yaozh16/topolayout/blob/main/crates/topolayout/examples/pipeline.rs) or try the [JSON input](https://github.com/yaozh16/topolayout/blob/main/examples/input-json/24-pipeline.json).

[![Deployment pipeline with parallel checks and a retry path from Canary to Build](https://raw.githubusercontent.com/yaozh16/topolayout/main/examples/output-svg/24-pipeline.json.svg)](https://github.com/yaozh16/topolayout/blob/main/crates/topolayout-render/examples/draw_pipeline.rs)

### One queue, two levels of detail

Compare 12 workers on the left with three pools on the right. Aggregation merges 24 paths into six. `show_members(true)` keeps each worker visible inside its pool. [Draw the SVG](https://github.com/yaozh16/topolayout/blob/main/crates/topolayout-render/examples/draw_worker_pools.rs), inspect the [layout only](https://github.com/yaozh16/topolayout/blob/main/crates/topolayout/examples/worker_pools.rs) or try the [JSON input](https://github.com/yaozh16/topolayout/blob/main/examples/input-json/25-worker-pools.json).

[![The same queue with 12 workers sharing routes on the left and three pools listing their members on the right](https://raw.githubusercontent.com/yaozh16/topolayout/main/examples/output-svg/25-worker-pools.json.svg)](https://github.com/yaozh16/topolayout/blob/main/crates/topolayout-render/examples/draw_worker_pools.rs)

## Quick start

Use Rust 1.90 or later. Choose the crate that produces the output your application needs.

[![In Rust, use topolayout for layout geometry, topolayout-render for SVG or PNG, and topolayout-json for JSON requests. C and C++ applications use topolayout-ffi for JSON requests. The topolayout CLI converts JSON or C4-PlantUML to JSON, SVG or PNG.](examples/output-svg/28-usage.json.svg)](examples/input-json/28-usage.json)

### Save an SVG or PNG with `Diagram`

```toml
[dependencies]
topolayout-render = { git = "https://github.com/yaozh16/topolayout.git" }
```

```rust,no_run
use topolayout_render::{Diagram, Icon};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut diagram = Diagram::new();
    diagram.add_node("CPU 0", 132., 48.)?.icon(Icon::Cpu);
    diagram.node("GPU 0")?.icon(Icon::Gpu).fill("#dff7f1");
    diagram.add_edge("CPU 0", "GPU 0")?.stroke("#007e73");
    diagram.save_as("hardware.svg")?; // Use "hardware.png" for PNG.
    Ok(())
}
```

Browse the [built-in icons](https://github.com/yaozh16/topolayout/blob/main/docs/guide.md#built-in-icons) or run the [two-GPU example](https://github.com/yaozh16/topolayout/blob/main/crates/topolayout-render/examples/styled.rs) with `cargo run --release -p topolayout-render --example styled`.

### Get geometry with `Graph`

Add the Git dependency to your `Cargo.toml` or use a [local path](https://github.com/yaozh16/topolayout/blob/main/docs/guide.md#rust-sdk).

```toml
[dependencies]
topolayout = { git = "https://github.com/yaozh16/topolayout.git" }
```

```rust
use topolayout::{Graph, LayoutError};

fn main() -> Result<(), LayoutError> {
    let mut graph = Graph::new();
    let gateway = graph.add_node("gateway", 120.0, 48.0)?;
    graph.add_default_node("api")?;
    graph.add_default_node("worker")?;
    let request = graph.add_edge("gateway", "api")?;
    graph.add_edge("gateway", "worker")?;

    let layout = graph.layout()?;
    println!("{:?}", layout.nodes[gateway].bounds);
    println!("{:?}", layout.edges[request].points);
    Ok(())
}
```

The default layout runs from top to bottom, with the origin at the top left. Use the IDs returned during graph construction to retrieve each node's rectangle and each edge's points.

Directed multigraphs can have cycles, edges in both directions, parallel edges, self-loops and disconnected components. The guide covers [direction and spacing](https://github.com/yaozh16/topolayout/blob/main/docs/guide.md#rust-sdk), [ports and constraints](https://github.com/yaozh16/topolayout/blob/main/docs/guide.md#constraints-and-grids) and [custom algorithms](https://github.com/yaozh16/topolayout/blob/main/docs/guide.md#custom-algorithms-and-incremental-layout).

### Use the CLI

Run this command from the repository root to lay out the [graph in the banner](https://github.com/yaozh16/topolayout/blob/main/examples/input-json/01-services.json).

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/01-services.json
```

The [JSON response](https://github.com/yaozh16/topolayout/blob/main/docs/interface.md) contains six rectangles in `nodes` and eight paths in `edges`. The single entry in `jumps` marks the arc on the path from API to Queue.

To [export an image](https://github.com/yaozh16/topolayout/blob/main/docs/guide.md#command-line) with the default styling, append `-o services.svg` or `-o services.png` to the command. The banner uses the same layout with custom colors and icons.

The [C API](https://github.com/yaozh16/topolayout/blob/main/docs/guide.md#c-api-and-dynamic-loading) accepts the same JSON request and returns the same geometry.

## Layout and performance

Browse the [gallery](https://github.com/yaozh16/topolayout/blob/main/docs/gallery.md) for runnable inputs and individual SVGs. To time 1,000 layouts of the same tree and draw the final result, use Node.js 22 and Cargo.

```sh
node benchmarks/examples.mjs --repeat 1000 examples/input-json/02-tree.json
```

Open `target/layouts/topolayout/tree.svg`. Omit the file name to run all examples. See [engine selection](https://github.com/yaozh16/topolayout/blob/main/docs/benchmarks.md#run-examples) to repeat a case with Shoal or Pele.

| Graph | Nodes / edges | Bundling | topolayout | Shoal |
|---|---:|:---:|---:|---:|
| 44-channel fan-out | 46 / 132 | Auto | 91.80 µs | 2.02 ms |
| Branching graph | 100 / 196 | Off | 524.40 µs | 3.27 ms |
| Branching graph | 1,000 / 1,996 | Off | 10.71 ms | 250.42 ms |

See the [full results and reproduction steps](https://github.com/yaozh16/topolayout/blob/main/docs/benchmarks.md).

## Development

- [Compatibility](https://github.com/yaozh16/topolayout/blob/main/docs/compatibility.md)
- [Code layout](https://github.com/yaozh16/topolayout/blob/main/docs/architecture/code-layout.md)
- [Tests](https://github.com/yaozh16/topolayout/blob/main/docs/guide.md#development-and-benchmarks)
- [Algorithms](https://github.com/yaozh16/topolayout/blob/main/docs/architecture/algorithms.md)
- [Doc layout](https://github.com/yaozh16/topolayout/blob/main/docs/architecture/doc-layout.md)

## Licensing

[MIT](https://github.com/yaozh16/topolayout/blob/main/LICENSE-MIT) or [Apache-2.0](https://github.com/yaozh16/topolayout/blob/main/LICENSE-APACHE)
