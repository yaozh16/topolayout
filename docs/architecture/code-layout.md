`[ ]` Planned · `[/]` In progress · `[x]` Complete · `[-]` Pending removal or migration

```text
topolayout/ — Graph layout library and its clients
├── [x] Cargo.toml — Defines the Rust workspace
├── [x] Cargo.lock — Pins workspace dependencies
├── [x] dist-workspace.toml — Configures CLI and FFI release targets and installers
├── [x] .github/workflows/features.yml — Tests Rust features and reports the core example size
├── [x] .github/workflows/release.yml — Publishes tagged CLI and FFI releases through cargo-dist
├── [x] .github/workflows/check-dist.yml — Checks both installers on each release architecture
├── [x] crates/ — Provides the layout engine and its interfaces
│   ├── [x] topolayout/ — Rust SDK with optional rendering, JSON and CLI features
│   │   ├── [x] Cargo.toml — Defines the SDK package
│   │   ├── [x] src/ — Implements the SDK and its optional features
│   │   │   ├── [x] lib.rs — Exports the SDK and forbids unsafe code
│   │   │   │   └── [x] core — Exposes the layout API with no external dependencies
│   │   │   ├── [x] bin/ — Contains executable targets
│   │   │   │   └── [x] topolayout/ — Processes requests from the command line
│   │   │   │       ├── [x] main.rs — Handles files, pipes and process exit status
│   │   │   │       ├── [x] mermaid.rs — Detects Mermaid diagrams and separates source statements
│   │   │   │       ├── [x] mermaid/ — Adapts Mermaid flowcharts to the shared layout and renderer
│   │   │   │       │   ├── [x] flowchart.rs — Maps nodes, links and subgraphs to JSON requests
│   │   │   │       │   └── [x] flowchart/ — Reads flowchart syntax
│   │   │   │       │       └── [x] syntax.rs — Reads node labels, shapes and link operators
│   │   │   │       ├── [x] puml.rs — Reads C4 diagrams
│   │   │   │       ├── [x] puml/ — Adapts C4 diagrams to JSON layout requests
│   │   │   │       │   ├── [x] layout.rs — Converts C4 cards and layout hints to JSON
│   │   │   │       │   └── [x] export.rs — Selects a layout and passes it to the output adapter
│   │   │   │       └── [x] renderer.rs — Maps JSON styles and measured lines to visible IDs
│   │   │   ├── [x] json/ — Adapts JSON v1 to the SDK
│   │   │   │   ├── [x] mod.rs — Converts JSON requests to SDK inputs
│   │   │   │   │   └── [x] compute — Processes one UTF-8 document
│   │   │   │   ├── [x] style.rs — Resolves class selectors, icons and member grid settings before measurement
│   │   │   │   ├── [x] text.rs — Resolves JSON dimensions and inherited text settings
│   │   │   │   ├── [x] output.rs — Encodes existing geometry and projected drawings as JSON
│   │   │   │   └── [x] prepared.rs — Supports repeated layout of a JSON graph
│   │   │   │       ├── [x] PreparedRequest — Holds the reusable SDK input
│   │   │   │       └── [x] Drawing — Encodes one result with its source IDs
│   │   │   ├── [x] render/ — Draws SVG and PNG diagrams in Rust
│   │   │   │   ├── [x] mod.rs — Exposes the Rust drawing API
│   │   │   │   │   └── [x] Diagram — Associates a graph with its drawing styles
│   │   │   │   ├── [x] c4/ — Measures and draws C4 diagrams
│   │   │   │   │   ├── [x] mod.rs — Draws cards, boundaries, captions and annotations
│   │   │   │   │   ├── [x] content.rs — Defines C4 display data and settings
│   │   │   │   │   ├── [x] icons.rs — Draws C4 symbols and frames
│   │   │   │   │   └── [x] text.rs — Composes text blocks from measured lines
│   │   │   │   ├── [x] canvas.rs — Composes drawings on a shared SVG canvas
│   │   │   │   ├── [x] export.rs — Saves SVG files and rasterizes PNG images
│   │   │   │   ├── [x] icons.rs — Defines built-in node symbols
│   │   │   │   ├── [x] style.rs — Associates drawing properties with visible IDs
│   │   │   │   ├── [x] style/ — Defines drawing configuration
│   │   │   │   │   └── [x] config.rs — Defines shared rendering defaults
│   │   │   │   ├── [x] svg.rs — Draws SVG from layout geometry
│   │   │   │   ├── [x] svg/ — Draws individual layout elements
│   │   │   │   │   ├── [x] nodes.rs — Fits node contents inside layout rectangles
│   │   │   │   │   ├── [x] shapes.rs — Sizes node outlines and attaches paths to their boundaries
│   │   │   │   │   └── [x] text.rs — Scales measured lines to fit a node or caption
│   │   │   │   └── [x] view.rs — Draws projected graphs with optional member detail
│   │   │   │       └── [x] DiagramView — Associates projected geometry with visible styles
│   │   │   ├── [x] contracts/ — Defines the public layout API
│   │   │   │   ├── [x] mod.rs — Defines the graph and layout contracts
│   │   │   │   │   ├── [x] Graph — Stores the ordered input graph
│   │   │   │   │   ├── [x] LayoutOptions — Controls engine behavior
│   │   │   │   │   ├── [x] LayoutResult — Exposes the drawing geometry
│   │   │   │   │   └── [x] LayoutError — Describes layout and graph errors
│   │   │   │   ├── [x] arrangement.rs — Defines recursive sibling arrangements and cell alignment
│   │   │   │   ├── [x] constraints.rs — Specifies placement rules and ports
│   │   │   │   ├── [x] groups.rs — Defines physical containment
│   │   │   │   ├── [x] labels.rs — Attaches multiline labels to edges
│   │   │   │   ├── [x] text.rs — Resolves node and caption sizes before layout
│   │   │   │   │   ├── [x] Dimension — Selects automatic or fixed sizing on one axis
│   │   │   │   │   ├── [x] TextConfig — Sets text metrics and padding
│   │   │   │   │   └── [x] TextLayout — Stores measured lines and dimensions
│   │   │   │   ├── [x] engine.rs — Defines engine extension points
│   │   │   │   │   ├── [x] LayoutAlgorithm — Supplies custom node placement
│   │   │   │   │   └── [x] LayoutSession — Reuses component layouts across edits
│   │   │   │   └── [x] view.rs — Defines logical views
│   │   │   │       ├── [x] ViewSpec — Describes a projection of the input graph
│   │   │   │       ├── [x] ViewLayout — Exposes the visible drawing
│   │   │   │       └── [x] OriginMap — Associates visible items with original IDs
│   │   │   ├── [x] geometry.rs — Defines coordinates, rectangles and open-interval collision tests
│   │   │   ├── [x] graph.rs — Represents connected components and their layers
│   │   │   │   ├── [x] Component — Represents a weakly connected subgraph
│   │   │   │   └── [x] Layers — Represents the layered graph for placement and routing
│   │   │   ├── [x] layout.rs — Places nodes in a flat graph
│   │   │   │   └── [x] solve_with — Supports alternate component placement strategies
│   │   │   ├── [x] layout/ — Implements placement policies
│   │   │   │   ├── [x] alignment.rs — Aligns branches and long paths
│   │   │   │   ├── [x] arrange.rs — Measures and places nested sibling blocks
│   │   │   │   ├── [x] constraints.rs — Applies geometric constraints
│   │   │   │   ├── [x] content.rs — Measures icons, titles and member grids
│   │   │   │   ├── [x] tracks.rs — Shares row and column geometry across grids and flex layouts
│   │   │   │   ├── [x] incremental.rs — Caches reusable component geometry
│   │   │   │   └── [x] packing.rs — Arranges disconnected components
│   │   │   ├── [x] routing.rs — Routes edges between placed nodes
│   │   │   ├── [x] routing/ — Implements routing policies
│   │   │   │   ├── [x] channels.rs — Allocates paths between layers
│   │   │   │   ├── [x] contacts.rs — Finds common contacts on facing sibling rectangles
│   │   │   │   ├── [x] corners.rs — Fits quarter circles at orthogonal bends
│   │   │   │   ├── [x] path.rs — Connects endpoints around obstacles
│   │   │   │   ├── [x] labels.rs — Places edge labels and expands the canvas
│   │   │   │   ├── [x] jumps.rs — Places crossing decorations
│   │   │   │   └── [x] obstacles.rs — Indexes nearby geometry
│   │   │   ├── [x] compound.rs — Lays out nested groups
│   │   │   ├── [x] compound/ — Handles links between groups
│   │   │   │   ├── [x] boundary.rs — Allocates group boundary contacts
│   │   │   │   ├── [x] channels.rs — Selects orthogonal paths between sibling groups
│   │   │   │   ├── [x] direct.rs — Straightens clear routes between aligned nodes across groups
│   │   │   │   ├── [x] peers.rs — Aligns sibling groups with reciprocal links
│   │   │   │   └── [x] terminals.rs — Arranges independent terminals in aligned groups
│   │   │   └── [x] view/ — Computes visible graph geometry
│   │   │       ├── [x] mod.rs — Draws a projection of the original graph
│   │   │       ├── [x] projection.rs — Maps aggregated items to visible nodes and edges
│   │   │       ├── [x] regions.rs — Defines membership backgrounds
│   │   │       └── [x] bundles.rs — Identifies shared route segments
│   │   ├── [x] examples/ — Demonstrates the Rust API with one directory per JSON input
│   │   │   └── [x] <example_name>/ — Contains the two generated programs for a graph
│   │   │       ├── [x] main.rs — Prints the layout and any projection data
│   │   │       └── [x] draw.rs — Draws the graph with the render feature
│   │   └── [x] tests/ — Checks the core API and optional features
│   │       ├── [x] cli/ — Checks CLI behavior
│   │       │   ├── [x] main.rs — Runs CLI integration tests
│   │       │   ├── [x] data/ — Supplies CLI test inputs
│   │       │   │   ├── [x] 25-worker-pools.json — Links to the worker comparison input
│   │       │   │   ├── [x] 26-styled.json — Links to the styled hardware input
│   │       │   │   ├── [x] 27-member-detail.json — Links to the member detail input
│   │       │   │   ├── [x] containers.mmd — Links to the Mermaid C4 container example
│   │       │   │   ├── [x] diagram.puml — Defines a C4 diagram with nested boundaries
│   │       │   │   ├── [x] flowchart.mmd — Links to the Mermaid flowchart example
│   │       │   │   ├── [x] graph.json — Defines a graph with nested groups
│   │       │   │   └── [x] rows.puml — Aligns elements with return and parallel edges
│   │       │   ├── [x] documents.rs — Compares file and pipe results
│   │       │   ├── [x] mermaid.rs — Checks Mermaid layouts, images and CLI failures
│   │       │   ├── [x] sizing.rs — Checks font sizes for automatic nodes and titles
│   │       │   └── [x] styles.rs — Compares styled image exports with Rust diagrams and JSON geometry
│   │       ├── [x] json/ — Checks the JSON contract
│   │       │   ├── [x] main.rs — Checks projected geometry and identifiers
│   │       │   └── [x] sizing.rs — Checks automatic dimensions before and after projection
│   │       ├── [x] render/ — Checks the drawing API
│   │       │   ├── [x] main.rs — Runs rendering integration tests
│   │       │   ├── [x] diagram.rs — Exercises styled diagrams and existing layouts
│   │       │   ├── [x] shapes.rs — Checks path contacts on nonrectangular nodes
│   │       │   └── [x] views.rs — Checks aggregate and collapsed member detail
│   │       ├── [x] data/ — Supplies SDK regression inputs
│   │       │   └── [x] graphs.txt — Stores small directed multigraphs
│   │       ├── [x] alignment.rs — Checks alignment and crossing geometry
│   │       ├── [x] constraints.rs — Checks placement constraints and ports
│   │       ├── [x] direct.rs — Checks straight routes and protected detours across groups
│   │       ├── [x] engines.rs — Checks extension points and reuse
│   │       ├── [x] fans.rs — Checks bundled communication paths
│   │       ├── [x] groups.rs — Checks containment and inter-group routes
│   │       ├── [x] layout.rs — Checks geometry and scalability
│   │       └── [x] views.rs — Checks projection and original IDs
│   └── [x] topolayout-ffi/ — Exposes the native C API
│       ├── [x] Cargo.toml — Defines the static and shared libraries
│       ├── [x] src/ — Implements the C ABI
│       │   └── [x] lib.rs — Exports the C ABI v1 symbols and defines buffer ownership
│       ├── [x] include/ — Supplies client declarations
│       │   └── [x] topolayout.h — Declares the C ABI v1 contract
│       └── [x] examples/ — Demonstrates native integration
│           └── [x] consumer.c — Calls the static or dynamically loaded library
├── [x] examples/ — Pairs runnable CLI inputs with their diagrams
│   ├── [x] input-json/ — Supplies JSON graph requests
│   ├── [x] input-puml/ — Supplies C4 diagrams
│   ├── [x] input-mermaid/ — Supplies Mermaid C4 and flowchart examples
│   └── [x] output-svg/ — Stores the rendered gallery images
├── [x] scripts/ — Supports development and packaging
│   ├── [x] check-dist.sh — Tests the installed CLI and shared library with the packaged C header
│   ├── [x] check-features.sh — Tests the feature combinations and dependency trees
│   ├── [x] check-ffi.sh — Compares both native interfaces with the CLI
│   ├── [x] release.sh — Builds and checks the native archive
│   ├── [x] codegen/ — Generates Rust examples from JSON inputs
│   │   ├── [x] generate.mjs — Writes or checks the sources and Cargo example targets
│   │   ├── [x] examples.mjs — Shares input paths and target names with the gallery
│   │   ├── [x] graph.mjs — Emits graph construction and text measurement
│   │   ├── [x] layout.mjs — Emits options, constraints and view specifications
│   │   ├── [x] render.mjs — Selects drawing APIs and maps labels to visible items
│   │   ├── [x] styles.mjs — Applies style rules to original and visible IDs
│   │   ├── [x] text.mjs — Emits text dimensions and metrics for nodes and titles
│   │   └── [x] rust.mjs — Formats Rust literals, loops and imports
│   └── [x] gallery/ — Renders example layouts
│       ├── [x] generate.mjs — Writes the gallery index, diagrams and icon reference
│       ├── [x] check.mjs — Compares Rust examples with the JSON adapter and CLI
│       ├── [x] render.mjs — Draws one engine result as a standalone SVG
│       └── [x] paths.mjs — Draws rounded bends and line jumps in SVG paths
└── [x] benchmarks/ — Isolates comparison engines and measurement dependencies
    ├── [x] Cargo.toml — Defines the benchmark workspace
    ├── [x] Cargo.lock — Pins the benchmark dependencies
    ├── [x] examples.mjs — Runs selected examples across layout engines
    ├── [x] engines/ — Adapts public JSON inputs to each measured engine
    │   ├── [x] main.rs — Measures repeated Rust layout calls
    │   ├── [x] topolayout.rs — Calls the Topolayout SDK through a prepared request
    │   ├── [x] shoal.rs — Adapts measured graphs to Shoal
    │   └── [x] pele.mjs — Measures Pele layouts on independent graph copies
    ├── [x] run.sh — Runs the controlled comparison suite
    ├── [x] limits.sh — Sets process limits and CPU affinity
    ├── [x] benchmark.py — Measures layout and integration costs
    ├── [x] calls.c — Measures C API calls
    ├── [x] consumer.sh — Measures downstream builds
    ├── [x] src/ — Runs synthetic Rust benchmarks
    │   ├── [x] main.rs — Samples SDK and Shoal execution
    │   ├── [x] input.rs — Generates seeded workloads
    │   └── [x] memory.rs — Measures heap use
    ├── [x] comparisons/ — Presents engine comparisons
    │   ├── [x] metrics.mjs — Measures node placement and orthogonal routes
    │   ├── [x] metrics.test.mjs — Tests intersections, overlaps and line jumps
    │   ├── [x] quality.mjs — Compares geometry on shared examples
    │   ├── [x] tables.py — Formats quality and runtime measurements as Markdown
    │   ├── [x] update.py — Refreshes saved measurements and documentation tables
    │   ├── [x] update_test.py — Tests benchmark publication and saved results
    │   └── [x] time-pele.mjs — Times Pele on graphs from the Rust generator
    ├── [x] topology/ — Evaluates synthetic networks
    │   ├── [x] cases.py — Defines synthetic graph families
    │   ├── [x] regression.py — Compares SDK timing across revisions
    │   ├── [x] report.py — Measures network geometry
    │   └── [x] stress.py — Exercises large graphs and ID mappings
    └── [x] baselines/ — Holds the latest benchmark results
        ├── [x] quality.csv — Records layout quality by engine
        └── [x] timing.csv — Records layout time and memory usage
```
