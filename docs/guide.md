# topolayout user guide

[Home](../README.md) · [Rust SDK](#rust-sdk) · [SVG, PNG and icons](#draw-an-svg-or-png-in-rust) · [Routing](#alignment-and-line-jumps) · [Groups](#nested-groups) · [Views and IDs](#aggregation-and-original-ids) · [Grids](#constraints-and-grids) · [CLI](#command-line) · [JSON walkthrough](#arrange-and-style-a-json-diagram) · [C API](#c-api-and-dynamic-loading)

The default build uses only the Rust standard library. See [Cargo.toml](../crates/topolayout/Cargo.toml) for the minimum Rust version. Run repository examples from the repository root.

## Rust SDK

Run `cargo add topolayout` in your application's directory. The crate root and `topolayout::core` both expose the layout API. No features are required.

Use `cargo add topolayout --features render,json` for SVG drawing and JSON input without the PNG rasterizer or command-line parser.

For local development, use a path dependency. This example assumes the two repositories share a parent directory.

```toml
[dependencies]
topolayout = { path = "../topolayout/crates/topolayout" }
```

```rust
use topolayout::{Direction, Graph, LayoutError, LayoutOptions};

fn main() -> Result<(), LayoutError> {
    let mut graph = Graph::new();
    let gateway = graph.add_node("gateway", 120.0, 50.0)?;
    graph.add_default_node("auth")?;
    graph.add_default_node("cache")?;
    let request = graph.add_edge("gateway", "auth")?;
    graph.add_edge("gateway", "cache")?;

    let result = graph.layout()?;
    println!("{:?}", result.nodes[gateway].bounds);
    println!("{:?}", result.edges[request].points);

    let options = LayoutOptions::default()
        .direction(Direction::LeftToRight)
        .node_spacing(40.0)
        .rank_spacing(80.0);
    let horizontal = graph.layout_with(&options)?;
    println!("{} × {}", horizontal.width, horizontal.height);
    Ok(())
}
```

`Graph::add_default_node` uses a fixed 96 × 40 rectangle. Use `Graph::add_node` for measured dimensions. Use the same drawing unit for dimensions and spacing. These values must be finite and positive.

Give each node a unique name. Add both endpoints before you add an edge. If you already have the node IDs, call `graph.add_edge_by_id(a, b)?` to skip name lookup. Node and edge IDs are insertion indices into their respective result arrays. Use two edges in opposite directions for a bidirectional connection. Each parallel edge gets its own path.

Use `topolayout::TextLayout::measure(text, &config)?` to get the rectangle and display lines for a node or caption. Pass `size.width` and `size.height` to `Graph::add_node`. The engine estimates character widths without loading system fonts.

Enable `json` to process a UTF-8 request with `topolayout::json::compute(bytes)?`. To reuse a graph, call `topolayout::json::PreparedRequest::parse(bytes)?`. The result exposes `graph()`, `options()` and `view_spec()`. Call `layout()?` once per drawing. Use `drawing.geometry()` for rendering and `drawing.to_json()?` for JSON with the original IDs, text and view mappings. For a graph you build directly, `topolayout::json::encode(&layout, &options, &node_ids, &group_ids)?` takes a computed `LayoutResult` and ID slices in insertion order.

## Draw an SVG or PNG in Rust

Enable `render` for SVG drawing with no third-party dependencies. Enable `png` for both SVG and PNG. Only the PNG exporter needs `resvg`.

```sh
cargo add topolayout --features render
```

```rust,no_run
use topolayout::render::{Diagram, Icon};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut graph = Diagram::new();
    graph.add_node("CPU 0", 132., 48.)?.icon(Icon::Cpu);
    graph.node("GPU 0")?.icon(Icon::Gpu).fill("#5be5d0");
    graph.add_edge("CPU 0", "GPU 0")?.stroke("#3866b1");
    graph.save_as("hardware.svg")?;
    Ok(())
}
```

`save_as` uses the file extension to select SVG or PNG. For PNG, change the dependency to `features = ["png"]` and call `graph.save_as("hardware.png")?`. Without `png`, that call returns `Unsupported` and leaves the file untouched. A missing or unknown extension returns `InvalidInput`.

`add_node` keeps the supplied dimensions. `node` estimates a width from the label and reserves room for an icon. Use `graph.svg()?` to get a string or `graph.layout()?` to get the geometry. If you already have a layout, pass it to `Svg::new` with `Styles` and your node and group labels.

Set the page color with `diagram.background("#f4f7fc")` or a JSON style rule such as `{"background": "#f4f7fc"}`. Use `add_labeled_edge("Canary", "Build", "retry build")?` to reserve space for a caption. On that edge, `stroke` colors the route and arrowhead, `fill` colors the caption background and `color` sets its text. See the [deployment pipeline](../crates/topolayout/examples/pipeline/draw.rs).

The [Rust example](../crates/topolayout/examples/styled/draw.rs) and [JSON example](../examples/input-json/26-styled.json) below draw the same pair of GPUs. Click the image to see the Rust code.

[![Two GPUs connected to a CPU in one NUMA domain](../examples/output-svg/26-styled.json.svg)](../crates/topolayout/examples/styled/draw.rs)

```sh
cargo run --release --features render --example draw_styled
cargo run --release --features cli -- layout examples/input-json/26-styled.json -o devices.svg
cargo run --release --features cli -- layout examples/input-json/26-styled.json -o devices.png
```

### Fit nodes and captions to text

Use `add_text_node` and `add_text_edge` to measure text and reuse the same lines for SVG and PNG. This example fixes the node width and lets the height grow. The edge label uses its natural size.

```rust
use topolayout::render::{Diagram, Dimension, TextConfig};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut diagram = Diagram::new();
    let config = TextConfig {
        width: Dimension::Fixed(120.),
        ..TextConfig::node()
    };
    diagram.add_text_node("read", "Read input files", &config)?;
    diagram.add_text_node("write", "Write results", &config)?;
    diagram.add_text_edge("read", "write", "Send results", &TextConfig::edge_label())?;
    diagram.save_as("files.svg")?;
    Ok(())
}
```

Set `height` to `Dimension::Fixed(h)` to keep manual breaks and shrink the text to fit. Icons share the available space with the text. See the [four sizing modes](interface.md#text-layout) for the corresponding JSON fields and defaults.

### Built-in icons

Use `Icon::Cpu` in Rust or `"icon": "cpu"` in a [JSON style rule](interface.md#image-styles). The renderer embeds each selected path in the SVG. To use the paths in a custom renderer, iterate over `Icon::ALL` or run `topolayout icons` to get a JSON object mapping names to SVG paths in a 20 × 20 coordinate system.

To put an icon above its label, chain `.icon(Icon::Scan).icon_position(IconPosition::Top)` in Rust or use `{"nodes": ["Scan"], "icon": "scan", "icon_position": "top"}` in JSON. The other positions are `Left` (default), `Right` and `Bottom`. Fixed nodes keep their rectangles. For automatic sizing, `add_text_node` and JSON nodes include the icon and gap when measuring and wrapping the label.

![Built-in icons and their JSON names](assets/icons.svg)

### Show members inside a projected node

By default, an aggregate or collapsed group shows its own name. Use `show_members_for("Pool A", true)` to reveal one pool, or `show_members(true)` for the entire view. A named setting takes precedence over the view default regardless of call order. Set it to `false` to keep a specific pool compact.

```rust
use topolayout::render::{Diagram, LayoutError, Size, ViewSpec};

fn main() -> Result<(), LayoutError> {
    let mut diagram = Diagram::new();
    let mut workers = Vec::new();
    for name in ["W01", "W02", "W03", "W04"] {
        diagram.node(name)?;
        workers.push(diagram.as_graph().node_id(name).unwrap());
    }
    let mut spec = ViewSpec::new();
    spec.aggregate("Pool A", &workers, Size { width: 132., height: 112. })?;
    let mut view = diagram.view(&spec)?;
    let compact = view.svg()?;
    let detailed = view.show_members_for("Pool A", true).svg()?;
    assert!(!compact.contains("W01") && detailed.contains("W01"));
    Ok(())
}
```

For an existing group, use `spec.collapse_with_size(group_id, size)?` in place of `aggregate`. Choose a larger proxy for many members or long labels. The grid scales down to fit. Use `view.layout()` to inspect the projection and `view.styles` to style visible IDs. Merged routes inherit the first original edge's style.

The renderer uses `origins.nodes` to lay out members with the SDK grid. Internal edges stay hidden. Changing detail in a Rust `DiagramView` keeps the supplied outer geometry and edge mappings. In JSON, [`show_members`](interface.md#aggregation-and-collapse) contributes to automatic sizing before layout.

To set the spacing in Rust, use `view.styles.render.member_grid.column_gaps = Some(topolayout::Gaps::Uniform(8.0))`. Set `row_gaps` separately. Use `Gaps::Each(vec![8.0, 16.0])` for different gaps between three columns.

```sh
cargo run --release --features render --example draw_member_detail
cargo run --release --features cli -- layout examples/input-json/27-member-detail.json -o member-detail.svg
```

In the [Rust drawing](../crates/topolayout/examples/member_detail/draw.rs), `db` identifies the group and `Storage` is its title. The graph reserves room for the measured title. After collapse, `Svg` uses the group title for the visible node and the original labels `East` and `West` for its members.

[![Pool A and Storage show their members while Pool B stays compact](../examples/output-svg/27-member-detail.json.svg)](../examples/input-json/27-member-detail.json)

### Compare two groups in one diagram

The [Rust example](../crates/topolayout/examples/worker_pools/draw.rs) and [JSON input](../examples/input-json/25-worker-pools.json) place two copies of the queue side by side. The left group shows every worker. Only the right group's workers appear in the three aggregates. One call to `view.save_as("worker-pools.svg")?` draws the [whole comparison](gallery.md#worker-pools).

Use `add_labeled_node("left-W01", 68., 28., "W01")?` to give a node a distinct ID while showing the same label on both sides. In JSON, use `id` and `text`. The example uses `align` and `equal_group_size` to keep the frames aligned.

### Combine layouts on one canvas

For independently computed layouts, set the `Canvas` background before drawing. Call `diagram.drawing(&layout).draw_into(&mut canvas, x, y)?` for the original layout and `view.drawing()?.draw_into(&mut canvas, x, y)?` for the projection. Each offset places the layout's origin without adding page margins. The canvas shares arrow definitions across drawings.

Use `canvas.save_as(path)?` to write the result. For custom decorations, `std::fmt::Write` writes raw SVG into the canvas. Wrap user text in `topolayout::render::Label` when inserting it into an SVG text element.

## Geometry

- The origin is at the top left. X increases to the right and Y increases downwards. Rectangle coordinates specify the top left corner. Edge endpoints lie on the rectangle boundary. Points follow the input edge direction. Allow space for arrowheads when rendering.
- The default layout runs from top to bottom with orthogonal edges. Nodes in one layer have a gap of 60 units. Layers have at least 72 units between them. Both channel spacing and preferred port spacing are 16 units. Narrow nodes can have closer ports. All four directions preserve the input node dimensions.
- Orthogonal routing assigns channels between layers. Long edges use dummy nodes to bypass intermediate nodes. Self-loops run along the side of the node. With `Routing::Straight`, ordinary edges connect the ports directly and may cross intermediate nodes. Self-loops still use polylines.
- You can lay out the same graph repeatedly. An empty graph returns zero width and height. Results are reproducible for the same ordered input. The layout can wrap disconnected components into rows or columns to avoid a long strip.
- Each connected component can contain up to 200,000 dummy nodes. Exceeding this limit returns `TooManyWaypoints`. The layout uses heuristics. Dense graphs can still contain crossings, overlapping segments and extra bends.

The built-in layered layout uses `Bundling::Auto` for orthogonal routes. Branches on the same side that run in the same direction can share a trunk. Tree branches and terminal fan-in or fan-out can share a trunk with as few as two edges. The router handles parallel edges, reciprocal edges and explicit ports separately.

Each edge keeps its full polyline in the original direction. To disable bundling, use `LayoutOptions::default().bundling(topolayout::Bundling::Off)`.

SVG and PNG round right-angle bends by default. For custom renderers, `result.rounded_corners()` gives the start, end, radius and sweep of each quarter circle in path order. The radius starts at 8 units and shrinks to fit short segments, nodes and jumps. The original `points` stay unchanged.

## Edge labels

Attach [labels](gallery.md#aggregation) before layout. The result includes their positions and the full canvas.

```rust
use topolayout::{EdgeLabel, Graph, LayoutError};

fn main() -> Result<(), LayoutError> {
    let mut graph = Graph::new();
    graph.add_default_node("cli")?;
    graph.add_default_node("engine")?;
    let edge = graph.add_edge("cli", "engine")?;
    graph.set_edge_label(edge, EdgeLabel::new(["hello", "line2", "line3"]))?;
    let layout = graph.layout()?;
    let label = layout.edges[edge].label.as_ref().unwrap();
    assert!(label.bounds.right() <= layout.width);
    Ok(())
}
```

`EdgeLabel::new` estimates widths from character advances and uses 19 units per line at font size 14. Override `label.size` for custom fonts or padding. Draw each label inside its returned `bounds` and connect it to its `anchor` when `leader()` returns a segment.

## Alignment and line jumps

In a [tree](../examples/output-svg/02-tree.json.svg), the layout tries to center each parent over its children. In a [long chain](../examples/output-svg/08-long-edges.json.svg) with one node per layer and one edge between adjacent layers, the layout tries to keep the main path straight. It routes long edges and [back edges](../examples/output-svg/09-cycle.json.svg) along the sides.

A semicircular arc helps distinguish a crossing from a branch. The [dense graph](../examples/output-svg/15-crossings.json.svg) below has 18 crossings. Use the full `points` array to highlight a selected edge.

![Line jumps in a dense graph](../examples/output-svg/15-crossings.json.svg)

```rust
use topolayout::{Graph, LayoutError};

fn main() -> Result<(), LayoutError> {
    let mut graph = Graph::new();
    for name in ["A", "B", "C", "D", "E", "F"] {
        graph.add_default_node(name)?;
    }
    for from in ["A", "B", "C"] {
        for to in ["D", "E", "F"] {
            graph.add_edge(from, to)?;
        }
    }
    let result = graph.layout()?;
    for jump in &result.jumps {
        let points = &result.edges[jump.edge].points;
        let segment = &points[jump.segment..=jump.segment + 1];
        println!("{:?} {:?}", segment, jump);
    }
    Ok(())
}
```

Orthogonal routes use `LineJump::Arc` by default. The engine can reduce the radius or fall back to a gap in tight spaces. Use `LineJump::Gap` for gaps or `LineJump::None` to skip crossing detection. Process `result.jumps` in order. The `side` field tells the renderer which way the arc curves. See the [drawing example](../scripts/gallery/paths.mjs) and [JSON request](../examples/input-json/15-crossings.json).

## Nested groups

Create a group with `graph.add_group("numa0")?`. Use `graph.set_parent("cpu0", "numa0")?` to move an existing node or group into it. Nodes and groups share a namespace. An item can have at most one direct parent. Setting a new parent moves the item. Use `graph.group_id("numa0")` to index `result.groups` and read the group bounds.

Groups express containment. Edges connect nodes. For example, create a single shared memory node in the common parent of several NUMA groups. Devices in different groups can connect to that node. Store HCCS and socket metrics and styles in your application by `EdgeId`. Group padding starts at `edge_spacing` and grows when routes need room to turn inside a group.

For the [hardware topology](../examples/input-json/16-hardware.json), call `graph.layout()?` after adding the nodes, groups and edges. The default layout puts the two groups on the same rank and gives each direction of the reciprocal link its own port. See the [result](../examples/output-svg/16-hardware.json.svg) and [group layout tests](../crates/topolayout/tests/groups.rs).

## Logical sets and shared resources

A node can belong to several sets. Call `graph.place_shared(resource, &users)?` to move a shared resource to the nearest common ancestor of its users.

The `layout_view` method tries to place members of a set next to each other. Draw separate background regions for members that remain apart. If a node belongs to three or more sets, the affected sets use marker nodes and membership edges. Draw the background `regions` in z-order, then draw the paths and nodes. See the [membership example](../examples/input-json/18-memberships.json).

```rust
use topolayout::{Graph, LayoutError, LayoutOptions, ViewSpec};

fn main() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    let a = g.add_default_node("A")?;
    let b = g.add_default_node("B")?;
    let c = g.add_default_node("C")?;
    let mut view = ViewSpec::new();
    view.add_membership("left", &[a, b])?;
    view.add_membership("right", &[b, c])?;
    let drawing = g.layout_view(&view, &LayoutOptions::default())?;
    assert_eq!(drawing.geometry.nodes.len(), 3);
    Ok(())
}
```

## Aggregation and original IDs

Keep the default bundling to reduce the number of separate tracks. To show fewer items, use `ViewSpec` to aggregate sibling nodes or collapse an entire group. Each view starts from the original graph. Expanding a group computes a new layout. Use the original IDs to look up channel types, bandwidth and samples in your application.

```rust
use topolayout::{Graph, LayoutError, LayoutOptions, Size, ViewSpec};

fn main() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    let source = g.add_default_node("source")?;
    let a = g.add_default_node("a")?;
    let b = g.add_default_node("b")?;
    let first = g.add_edge_by_id(source, a)?;
    let second = g.add_edge_by_id(source, b)?;
    let mut spec = ViewSpec::new();
    spec.aggregate("channels", &[a, b], Size { width: 120., height: 44. })?;
    let options = LayoutOptions::default();
    let summary = g.layout_view(&spec, &options)?;
    assert_eq!(summary.origins.edges[0], [first, second]);
    assert_eq!(summary.origins.node_map[a], summary.origins.node_map[b]);

    spec.expand_aggregate("channels");
    assert_eq!(g.layout_view(&spec, &options)?.geometry.edges.len(), 2);
    Ok(())
}
```

Use `collapse_group` and `expand_group` to change group visibility. Aggregation can merge external edges with matching visible endpoints, directions, ports and classes. To distinguish control flow from data flow, assign a class with `spec.set_edge_class(first, "control")`.

Look up hidden edges in `origins.internal_edges`. Inspect `bundles` to find the visible edges that use a shared segment. See the [before and after layouts](interface.md#aggregation-and-collapse) and the [44-channel layout](../examples/output-svg/20-channels.json.svg).

## Constraints and grids

```rust
use topolayout::{Algorithm, Axis, Graph, LayoutError, LayoutOptions, Port, Side};

fn main() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    g.add_default_node("left")?;
    g.add_default_node("right")?;
    g.pin("left", 10., 20.)?;
    g.order(Axis::X, &["left", "right"])?;
    g.align(Axis::Y, &["left", "right"])?;
    let e = g.add_edge("left", "right")?;
    g.set_ports(e, Some(Port { side: Side::Right, offset: 0.25 }), None)?;
    let grid = LayoutOptions::default().algorithm(Algorithm::Grid { columns: 2 });
    let result = g.layout_with(&grid)?;
    println!("{:?}", result.edges[e].points);
    Ok(())
}
```

A pin sets nonnegative coordinates for the top left corner in the container's content area. Ordering and center alignment apply to siblings. X increases to the right and Y increases downwards. The grid fills rows in insertion order and keeps its orientation.

To [arrange siblings](interface.md#sibling-arrangements) across shared rows and columns, give `Graph::arrange` or `Diagram::arrange` a grid. Each cell can contain a horizontal row, a vertical stack or another grid. In this example, the spacer leaves a clear path from A to D while the second column stacks B and C.

```rust
use topolayout::{Arrangement, Graph, LayoutError, Member};

fn main() -> Result<(), LayoutError> {
    let mut g = Graph::new();
    for name in ["A", "B", "C", "D", "E"] {
        g.add_default_node(name)?;
    }
    g.add_edge("A", "D")?;
    let stack = Arrangement::flex_tb(vec!["B".into(), "C".into()]);
    let space = Member::Spacer { width: 0.0, height: 0.0 };
    g.arrange(Arrangement::grid(vec![
        vec!["A".into(), "E".into()],
        vec![space, stack.into()],
        vec!["D".into()],
    ]))?;
    let drawing = g.layout()?;
    println!("{:?}", drawing.nodes);
    Ok(())
}
```

The SDK applies position constraints after the initial placement. A pin on a member moves its whole block and preserves the internal spacing. Conflicting constraints or a failure to resolve a local overlap return `ConstraintConflict`. A port offset ranges from 0 to 1 along a side, from left to right or top to bottom. An explicit port fixes the contact point. The angle of approach can vary.

## Command line

On x86-64 or ARM64 Linux with glibc, install the [prebuilt CLI](../README.md#clibinary) without Rust or Cargo. The installer uses `$CARGO_HOME/bin` or `~/.cargo/bin`. Set `TOPOLAYOUT_NO_MODIFY_PATH=1` to leave your shell's `PATH` unchanged.

To build from source, run `cargo install topolayout --features cli`. From a checkout, use `cargo install --path crates/topolayout --features cli`. Both the prebuilt CLI and the `cli` feature include JSON, SVG and PNG support.

Run `topolayout layout` with one UTF-8 [JSON request](interface.md), [C4-PlantUML diagram](../examples/input-puml/) or [Mermaid C4 or flowchart](#mermaid). The CLI writes JSON by default. Use `-o` or `--output` with a `.svg` or `.png` file name to render the graph.

In JSON, `{"id": "A"}` sizes the node to its text at the default font size. Use `{"id": "A", "width": 120, "height": "auto"}` for [automatic wrapping](interface.md#text-layout). Set `node_defaults` once to change the size for the graph. In the [service example](../examples/input-json/01-services.json), the nodes share a height of 56 and only Gateway overrides the width.

```sh
topolayout layout examples/input-json/01-services.json
topolayout layout examples/input-json/01-services.json -o services.svg
topolayout layout examples/input-json/17-numa.json -o numa.png
topolayout layout --format svg < examples/input-json/19-aggregate.json > aggregate.svg
```

Omit a file name or use `-` for standard input or output. Use `-f` or `--format` with `json`, `svg` or `png` to select the format for a pipe or override the file extension. On failure, the CLI writes a diagnostic to stderr and returns a nonzero exit status.

SVG and PNG show the same nodes, groups, membership regions and [line jumps](interface.md#arcs-and-gaps-at-crossings). PNG uses system fonts for labels. Install a font that covers the characters in your graph. The renderer scales PNG images down proportionally if either side exceeds 8192 pixels. SVG keeps the full layout size.

### Arrange and style a JSON diagram

This example draws a job queue in two columns. The API connects directly to the cache through an empty cell. The other column shows validation, a worker pool and the results database.

Save this request as `jobs.json`.

```json
{
  "font_size": 16,
  "member_defaults": {"text_layout": {"font_size": 13}},
  "edge_label_defaults": {"text_layout": {"font_size": 13}},
  "groups": [
    {"id": "jobs", "text": "Job processing", "class": "pipeline"},
    {"id": "pool", "text": "Worker pool", "class": "service", "parent": "jobs"}
  ],
  "nodes": [
    {"id": "api", "text": "API", "class": "service", "parent": "jobs"},
    {"id": "queue", "text": "Queue", "class": "service", "parent": "jobs"},
    {"id": "check", "text": "Validate", "class": "service", "parent": "jobs"},
    {"id": "a", "text": "Worker A", "parent": "pool"},
    {"id": "b", "text": "Worker B", "parent": "pool"},
    {"id": "cache", "text": "Cache", "class": "storage", "parent": "jobs"},
    {"id": "db", "text": "Results", "class": "storage", "parent": "jobs"}
  ],
  "view": {"collapsed_groups": [{"id": "pool", "show_members": true}]},
  "constraints": [{
    "type": "grid",
    "column_gaps": 64,
    "row_gaps": 32,
    "rows": [
      ["api", "queue"],
      [{"type": "spacer"}, {"type": "flex_TB", "members": ["check", "pool"], "gap": 28}],
      ["cache", "db"]
    ]
  }],
  "edges": [
    {"source": "api", "target": "queue"},
    {"source": "queue", "target": "check"},
    {"source": "check", "target": "a"},
    {"source": "check", "target": "b"},
    {"source": "a", "target": "db", "class": "data"},
    {"source": "b", "target": "db", "class": "data"},
    {"source": "api", "target": "cache", "class": "data", "label": {"text": "lookup"}}
  ],
  "style": [
    {"render": {"member_grid": {"column_gaps": 8, "row_gaps": 6}}},
    {"groups": {"class": "pipeline"}, "stroke": "#94a3b8", "color": "#334155"},
    {"nodes": {"class": "service"}, "fill": "#edf4ff", "stroke": "#3866b1"},
    {"nodes": {"class": "storage"}, "icon": "database", "fill": "#e6f7f2", "stroke": "#007e73"},
    {"nodes": ["cache"], "icon": "cpu"},
    {"edges": {"class": "data"}, "stroke": "#007e73", "dashed": true}
  ]
}
```

Run these commands in the directory containing `jobs.json` to draw the diagram and inspect its geometry.

```sh
topolayout layout jobs.json -o jobs.svg
topolayout layout jobs.json -o jobs.layout.json
```

The drawing has six visible nodes and five paths. The two workers appear inside the pool. Their incoming edges merge into one visible path, as do their outgoing edges. See `view.origins.edges` in the JSON result for the original edge indices.

#### Change the layout

- **Keep columns aligned.** `grid` shares column widths across rows. The middle row puts `check` above `pool` with `flex_TB`. Change it to `flex_LR` to put them side by side. The grid adjusts the column width.
- **Leave a cell open.** `spacer` keeps the first column free for the lookup path. It adds no routing obstacle. In a Flex row, `{"type":"spacer","width":40}` reserves 40 units plus a gap on each side.
- **Align one item.** Replace `"queue"` in the first row with `{"id":"queue","align_x":"start"}` to align it with the left edge of its cell. Use `"stretch_x":true` to fill the column instead.
- **Let edges find their contacts.** Omit `from_port` and `to_port` for automatic routing. To fix just the start of an edge, set `"from_port":{"side":"bottom","offset":0.25}` on that edge. The other end remains automatic.

#### Change the text and styles

- **Set the font size once.** The root `font_size` applies across the diagram. Here, member and edge label defaults keep those two roles at 13. Remove both overrides to use 16 throughout.
- **Change just the titles.** Set `group_defaults.text_layout.font_size` for expanded frames like Job processing. Use `proxy_defaults.text_layout.font_size` for aggregates and collapsed groups like Worker pool. See [text layout](interface.md#text-layout) for local overrides.
- **Let the pool grow.** Add `{"id":"c","text":"Worker C","parent":"pool"}` to `nodes`. The pool gains a second row and the bottom row of the outer grid moves down. Set `member_grid.row_gaps` to adjust the space between member rows.
- **Limit the width.** Set `"width":160` on the `pool` entry in `view.collapsed_groups` and leave out `height`. The member labels wrap and the pool gets taller as needed. Fix both dimensions to scale the grid into a specific rectangle.
- **Reuse a style.** The `storage` rule gives both nodes an icon and colors. The next rule replaces only the cache icon. [Style rules](interface.md#image-styles) apply in order, field by field. Edge classes keep the data paths dashed even if you reorder the input edges.
- **Style a collapsed group.** The pool keeps its `service` class when collapsed. Use `nodes` to style the replacement node and `groups` to style an expanded frame. Members keep their own classes.

### C4-PlantUML

```sh
topolayout layout examples/input-puml/01-system-context.puml -o context.svg
topolayout layout examples/input-puml/02-containers.puml -o containers.png
topolayout layout < examples/input-puml/03-cli-components.puml
```

The CLI recognizes `.puml` files and input that starts with `@startuml`. JSON v1 uses aliases as IDs. C4 diagrams use independent routes with the default line jumps. SVG and PNG include names, descriptions, technologies and relationship labels.

The CLI converts C4 elements and directions into a JSON layout request. `topolayout::render::c4::Artwork` supplies card sizes and edge labels. JSON, SVG and PNG use the same selected layout.

Use one statement per line. The CLI recognizes the built-in C4 context, container and component includes locally. It does not run Java, execute a preprocessor or load other includes.

| Feature | Supported syntax |
|---|---|
| Elements | `Person`, `System`, `System_Ext`, `Container`, `ContainerDb`, `Component` |
| Nested boundaries | `System_Boundary`, `Container_Boundary`, `Boundary` |
| Relationships | `Rel`, `Rel_R`, `Rel_D` |
| Placement | `LAYOUT_TOP_DOWN()`, `Lay_R` |
| Annotations | `title`, `legend bottom`, `note right of`, `\n` in quoted text |
| Skin parameters | `defaultFontName`, `legendFontColor`, `legendBackgroundColor`, `legendBorderColor` |

### Mermaid

```sh
topolayout layout examples/input-mermaid/01-containers.mmd -o containers.svg
topolayout layout examples/input-mermaid/02-flowchart.mmd -o flowchart.png
topolayout layout < examples/input-mermaid/02-flowchart.mmd
```

The CLI recognizes `.mmd` and `.mermaid` files, with case-insensitive extensions. Standard input is detected from its diagram header after blank lines and `%%` comments. Both formats use topolayout's layout engine and visual style. Rendering runs locally in Rust.

Use one statement per line. Flowchart statements can also be separated by semicolons. Quoted labels can contain punctuation and Unicode. Use `<br>`, `<br/>`, `<br />` or `\n` in quoted text for line breaks. Input must contain the diagram source without Markdown fences or YAML frontmatter.

#### C4 diagrams

```text
C4Container
    Person(user, "Customer")
    Container_Boundary(app, "Application") {
        Container(api, "API", "Rust", "Accepts requests")
        ContainerDb(db, "Storage", "SQL")
    }
    Rel(user, api, "Calls", "HTTPS")
    BiRel(api, db, "Read, write")
```

| Feature | Supported syntax |
|---|---|
| Headers | `C4Context`, `C4Container`, `C4Component`, `C4Dynamic`, `C4Deployment` |
| Elements | `Person`, `System`, `Container`, `Component`, their `_Ext` variants, and `Db` and `Queue` variants of systems, containers and components |
| Boundaries | `Boundary`, `Enterprise_Boundary`, `System_Boundary`, `Container_Boundary` |
| Deployment | `Deployment_Node`, `Node`, `Node_L`, `Node_R` with nested braces |
| Relationships | `Rel`, `BiRel`, `Rel_Back`, `RelIndex`, and `Rel_U`, `Rel_D`, `Rel_L`, `Rel_R` with their full-word aliases |
| Text | `title`, positional descriptions and technologies, `$descr`, `$techn` and boundary `$type` |

`BiRel` draws one path with two arrowheads. `Rel_Back` reverses the source and target. Dynamic diagrams number relationships in declaration order. `RelIndex` uses that order and ignores the supplied index. Queue elements use labeled cards. Deployment frames display their type in the heading.

Tags, sprites and links are omitted. `UpdateElementStyle`, `UpdateRelStyle` and `UpdateLayoutConfig` emit a warning and use topolayout's defaults. Deployment descriptions and Mermaid-specific styling are not rendered.

#### Flowcharts

```text
flowchart LR
    start([Request]) --> cached{Cached?}
    cached -->|Yes| done((Done))
    cached -- No --> db[(Database)]
    db -. fetch .-> done
```

| Feature | Supported syntax |
|---|---|
| Headers and direction | `flowchart` or `graph` with `TB`, `TD`, `BT`, `LR` or `RL`. Omitted direction uses `TB`. |
| Nodes | Bare IDs, `A[text]`, `A(text)`, `A([text])`, `A((text))`, `A{text}`, `A{{text}}`, `A[(text)]`, `A[[text]]` |
| Links | `-->`, `---`, `-.->`, `-.-`, `==>`, `===`, `<-->`, `<-.->`, `<==>` |
| Labels | `A -->\|text\| B`, `A -- text --> B`, `A -. text .-> B`, `A == text ==> B` |
| Chains and fan-out | `A --> B --> C`, `A & B --> C & D` |
| Groups | Nested `subgraph id [title]` / `end`, links to group frames, forward references |

Later node declarations replace earlier labels and shapes. Nodes and groups use their Mermaid IDs in JSON output. Images draw the requested shapes and attach paths to their outlines. JSON v1 reports rectangular bounds and routing contacts before the renderer extends contacts to a shape's outline. Arrowheads and stroke styles are image properties.

Flowchart CSS, `style`, `classDef`, `class`, `linkStyle`, local subgraph directions, click handlers, Markdown labels, extended link lengths, circle/cross arrowheads and the `@{...}` shape syntax are not supported. Other Mermaid diagram types are outside the CLI's scope. Unsupported statements return an error before the output file is opened.

## C API and dynamic loading

```sh
cargo build --release -p topolayout-ffi
bash scripts/check-ffi.sh
```

On Linux, the build produces `target/release/libtopolayout_ffi.a` and `target/release/libtopolayout_ffi.so`. Both use the same [C header](../crates/topolayout-ffi/include/topolayout.h) and JSON v1. Rust applications can link the core crate directly to avoid serialization.

Check that `topolayout_abi_version()` returns 1. Pass a zero-initialized `topolayout_buffer` for the result. Input and output are UTF-8 byte sequences with explicit byte counts and no trailing NUL. The caller must supply valid pointers and keep input and output memory separate.

| `topolayout_compute` status | Meaning |
|---|---|
| 0 | Success |
| 1 | Null pointer, length out of range or nonempty output buffer |
| 2 | Input or layout error with a diagnostic |
| 3 | Internal error |

Release the output with `topolayout_free` from the library that allocated it. Keep one owner per buffer and separate outputs for each thread. Before unloading the library, wait for all calls to finish, free the results and stop using the function pointers. The test script compares both [static and dynamic C calls](../crates/topolayout-ffi/examples/consumer.c) with the CLI.

## Custom algorithms and incremental layout

Pass a Rust implementation of `LayoutAlgorithm` to `graph.layout_using(&options, &algorithm)`. Each callback receives dimensions, connections and options for one container. Write local top left coordinates in input order. Groups participate in their parent layout as measured rectangles. The SDK then applies constraints and routes edges. See the [custom algorithm example](../crates/topolayout/tests/engines.rs).

```rust
use topolayout::{Graph, LayoutOptions, LayoutSession, LayoutError};

fn main() -> Result<(), LayoutError> {
    let mut graph = Graph::new();
    graph.add_default_node("a")?;
    graph.add_default_node("b")?;
    let mut session = LayoutSession::new();
    let options = LayoutOptions::default();
    let _first = session.layout(&graph, &options)?;
    graph.resize("a", 120., 40.)?;
    let _next = session.layout(&graph, &options)?;
    assert_eq!(session.reused_components(), 1);
    Ok(())
}
```

`LayoutSession` caches the previous layout of each component in a flat layered graph. It matches components by their first node index and compares dimensions and local edge order. It packs the components again and returns an independent result.

Changing the options invalidates the cache. Groups, position constraints, explicit ports and grids trigger a full layout. If a large graph has one connected component, editing it requires a full computation of that component. Call `clear()` to release the cache.

## Development and benchmarks

```sh
cargo run --release --example diamond
bash scripts/check-features.sh
cargo clippy --workspace --release --all-features --all-targets -- -D warnings
cargo tree -p topolayout --edges normal
bash scripts/release.sh
```

The feature checks build the default SDK in isolation, test each optional format and run the full workspace suite. They check that the default SDK and SVG renderer have no external build or runtime dependencies. CI also compares the stripped `diamond` executable with the same example from the first parent commit.

The local Linux packaging script requires Rust, Clippy, rustfmt, a C compiler, Python 3, `flock`, `tar` and `sha256sum`. It runs workspace tests and checks the C clients. It writes the SDK `.crate`, CLI, static and shared libraries, header, licenses, documentation and examples to `target` with a SHA-256 checksum. All build steps run locally.

### CLI and FFI releases

Pushing a tag that matches the workspace version triggers the [release workflow](../.github/workflows/release.yml). GitHub Actions builds the CLI and FFI separately on x86-64 and ARM64 Linux. It tests both installers on each architecture and publishes the archives, checksums, `topolayout-installer.sh` and `topolayout-ffi-installer.sh` to GitHub Releases. Publishing to crates.io is separate.

Use the cargo-dist version pinned in [dist-workspace.toml](../dist-workspace.toml). After changing dist settings, run `dist generate` and commit the updated workflow.

These commands check the release plan and test both installers on your Linux host without publishing.

```sh
dist generate --check
dist plan
dist build --artifacts=all --target "$(rustc -vV | sed -n 's/^host: //p')"
bash scripts/check-dist.sh
```

The check uses `jq` and a C compiler. It installs from `target/distrib` into a temporary home directory. It compares the installed CLI's output with the output of a C client that uses the packaged header and installed shared library.

## Regenerate the gallery

Every [JSON input](../examples/input-json/) has two standalone [Rust examples](../crates/topolayout/examples/). Run them from the repository root. Each `main.rs` prints geometry with the default features. Each `draw.rs` writes an SVG using the `render` feature. Both programs build the graph directly in Rust.

| Diagram | Draw the SVG | Inspect the layout |
|---|---|---|
| [Multi-GPU server](gallery.md#multi-gpu-server) | `cargo run --release --features render --example draw_gpu_server` | `cargo run --release --example gpu_server` |
| [Deployment pipeline](gallery.md#deployment-pipeline) | `cargo run --release --features render --example draw_pipeline` | `cargo run --release --example pipeline` |
| [Worker pools](gallery.md#worker-pools) | `cargo run --release --features render --example draw_worker_pools` | `cargo run --release --example worker_pools` |

To change an example, edit its JSON input. To add one, create a file such as `29-new-case.json`. Run these commands with Node.js 22, Cargo and rustfmt.

```sh
node scripts/codegen/generate.mjs
node scripts/gallery/generate.mjs
```

The [first script](../scripts/codegen/generate.mjs) writes the two sources under `crates/topolayout/examples/new_case/` and registers `draw_new_case` in the crate manifest. Cargo discovers `new_case` automatically. Run `node scripts/codegen/generate.mjs --check` to check for stale sources without changing them. Generating code is a repository maintenance step. Building and running the examples needs only Cargo and Rust.

The [gallery script](../scripts/gallery/generate.mjs) runs both examples for each input. It compares the full layout with the JSON adapter and the SVG with the CLI export, byte for byte. It also updates the [gallery](gallery.md), [images](../examples/output-svg/) and [icon reference](#built-in-icons). Unstyled graphs keep the gallery theme. The [PUML inputs](../examples/input-puml/) go directly through the CLI. Set the category, title and description in the gallery script's caption list.

To time repeated layout calls on the same examples, see [Run examples](benchmarks.md#run-examples).

[Performance and layout quality](benchmarks.md) · [Algorithms](architecture/algorithms.md) · [Code structure](architecture/code-layout.md)
