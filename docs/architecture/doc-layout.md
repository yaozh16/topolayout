`[ ]` Planned · `[/]` In progress · `[x]` Complete · `[-]` Pending removal or migration

```text
topolayout/ — Public documentation and runnable examples
├── [x] README.md — Introduces the library and quick start
├── [x] CHANGELOG.md — Lists changes and upgrade instructions for each release
├── [x] examples/ — Supplies CLI inputs and their rendered diagrams
│   ├── [x] input-json/ — Provides JSON graph examples
│   │   ├── [x] 01-services.json — A horizontal service dependency graph
│   │   ├── [x] 02-tree.json — Parent and child alignment
│   │   ├── [x] 03-diamond.json — A split and join
│   │   ├── [x] 04-chain.json — A straight path through consecutive layers
│   │   ├── [x] 05-fan-out.json — Outgoing branches with a common source
│   │   ├── [x] 06-fan-in.json — Incoming branches with a common destination
│   │   ├── [x] 07-dag.json — A directed acyclic graph with converging branches
│   │   ├── [x] 08-long-edges.json — Routes that skip layers
│   │   ├── [x] 09-cycle.json — Return routes beside a chain
│   │   ├── [x] 10-self-loops.json — Routes that return to the source node
│   │   ├── [x] 11-parallel.json — Multiple links between the same endpoints
│   │   ├── [x] 12-bidirectional.json — Reciprocal links
│   │   ├── [x] 13-disconnected.json — Packing of disconnected components
│   │   ├── [x] 14-mixed-sizes.json — Different node dimensions
│   │   ├── [x] 15-crossings.json — Line jumps in a dense graph
│   │   ├── [x] 16-hardware.json — Shared endpoints across two NUMA domains
│   │   ├── [x] 17-numa.json — Nested domains with one fixed port
│   │   ├── [x] 18-memberships.json — Overlapping sets and shared memory
│   │   ├── [x] 19-aggregate.json — Side-by-side views of aggregation and group collapse
│   │   ├── [x] 20-channels.json — Fan-out to 44 communication channels
│   │   ├── [x] 21-single.json — One isolated node
│   │   ├── [x] 22-empty.json — A graph without nodes
│   │   ├── [x] 23-gpu-server.json — Six GPUs and two network adapters across NUMA domains
│   │   ├── [x] 24-pipeline.json — A deployment pipeline with a labeled retry edge
│   │   ├── [x] 25-worker-pools.json — Compares twelve workers with three pools in two sibling groups
│   │   ├── [x] 26-styled.json — Built-in icons and colors for a hardware diagram
│   │   ├── [x] 27-member-detail.json — Selective member visibility for aggregates and collapsed groups
│   │   └── [x] 28-usage.json — How the Rust API, CLI and C library share the layout engine
│   ├── [x] input-mermaid/ — Demonstrates Mermaid C4 and flowcharts
│   │   ├── [x] 01-containers.mmd — A customer, an API and its database in nested boundaries
│   │   └── [x] 02-flowchart.mmd — A cache decision with labeled links and node shapes
│   ├── [x] input-puml/ — Demonstrates C4 diagrams
│   │   ├── [x] 01-system-context.puml — Command-line users and native applications that use Topolayout
│   │   ├── [x] 02-containers.puml — Gallery generation with Node.js and the CLI
│   │   ├── [x] 03-cli-components.puml — CLI modules and their calls to the Rust API
│   │   ├── [x] 04-layout-components.puml — Layered placement, routing and edge labels in the Rust SDK
│   │   └── [x] 05-topolayout-crates.puml — Rust features and the separate C library
│   └── [x] output-svg/ — Shows each JSON and C4 example as a standalone SVG
│       ├── [x] 01-services.json.svg — A horizontal service dependency graph
│       ├── [x] 02-tree.json.svg — Parent and child alignment
│       ├── [x] 03-diamond.json.svg — A split and join
│       ├── [x] 04-chain.json.svg — A straight path through consecutive layers
│       ├── [x] 05-fan-out.json.svg — Outgoing branches with a common source
│       ├── [x] 06-fan-in.json.svg — Incoming branches with a common destination
│       ├── [x] 07-dag.json.svg — A directed acyclic graph with converging branches
│       ├── [x] 08-long-edges.json.svg — Routes that skip layers
│       ├── [x] 09-cycle.json.svg — Return routes beside a chain
│       ├── [x] 10-self-loops.json.svg — Routes that return to the source node
│       ├── [x] 11-parallel.json.svg — Multiple links between the same endpoints
│       ├── [x] 12-bidirectional.json.svg — Reciprocal links
│       ├── [x] 13-disconnected.json.svg — Packing of disconnected components
│       ├── [x] 14-mixed-sizes.json.svg — Different node dimensions
│       ├── [x] 15-crossings.json.svg — Line jumps in a dense graph
│       ├── [x] 16-hardware.json.svg — Shared endpoints across two NUMA domains
│       ├── [x] 17-numa.json.svg — Nested domains with one fixed port
│       ├── [x] 18-memberships.json.svg — Overlapping sets and shared memory
│       ├── [x] 19-aggregate.json.svg — Side-by-side views of aggregation and group collapse
│       ├── [x] 20-channels.json.svg — Fan-out to 44 communication channels
│       ├── [x] 21-single.json.svg — One isolated node
│       ├── [x] 22-empty.json.svg — A graph without nodes
│       ├── [x] 23-gpu-server.json.svg — Opposing network adapters in a six-GPU server
│       ├── [x] 24-pipeline.json.svg — A highlighted return path through a deployment pipeline
│       ├── [x] 25-worker-pools.json.svg — One drawing of the queue before and after aggregation
│       ├── [x] 26-styled.json.svg — A styled CPU and two GPUs in one domain
│       ├── [x] 27-member-detail.json.svg — Two worker pools with different detail levels and a collapsed storage group
│       ├── [x] 28-usage.json.svg — How the Rust API, CLI and C library share the layout engine
│       ├── [x] 01-system-context.puml.svg — Command-line users and native applications that use Topolayout
│       ├── [x] 02-containers.puml.svg — Gallery generation with Node.js and the CLI
│       ├── [x] 03-cli-components.puml.svg — CLI modules and their calls to the Rust API
│       ├── [x] 04-layout-components.puml.svg — Layered placement, routing and edge labels in the Rust SDK
│       └── [x] 05-topolayout-crates.puml.svg — Rust features and the separate C library
└── [x] docs/ — Documents usage, architecture and evaluation
    ├── [x] guide.md — Explains how to use the SDK, CLI and C API
    ├── [x] interface.md — Specifies JSON v1 requests and responses
    ├── [x] gallery.md — Pairs each JSON and C4 diagram with its input and command
    ├── [x] compatibility.md — Defines version and compatibility guarantees
    ├── [x] benchmarks.md — Explains how to run examples and interpret measurements
    ├── [x] architecture/ — Describes the implementation and repository structure
    │   ├── [x] algorithms.md — Explains placement, routing and graph projection
    │   ├── [x] code-layout.md — Maps source files and major definitions to responsibilities
    │   └── [x] doc-layout.md — Maps documentation paths to their purposes
    ├── [x] assets/ — Supplies project artwork
    │   ├── [x] icons.svg — Shows built-in node icons with their JSON names
    │   ├── [x] pele-crossings.svg — Shows Pele routes for the crossing comparison
    │   ├── [x] shoal-crossings.svg — Shows Shoal routes for the crossing comparison
    │   └── [x] topolayout.svg — Illustrates service dependencies in the README banner
    └── [x] decisions/ — Records engineering decisions
        └── [x] verifications/ — Records decisions on validation
            └── [x] denied_and_approved.md — Identifies approved and rejected checks
```
