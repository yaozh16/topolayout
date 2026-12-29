# Layout gallery

| Category | Examples |
|---|---|
| Applications | [Service dependencies](#service-dependencies), [Communication channels](#communication-channels), [Multi-GPU server](#multi-gpu-server), [Deployment pipeline](#deployment-pipeline), [Worker pools](#worker-pools), [Built-in icons](#built-in-icons), [Topolayout architecture](#topolayout-architecture) |
| Graph shapes | [Tree](#tree), [Diamond](#diamond), [Chain](#chain), [Directed acyclic graph](#directed-acyclic-graph) |
| Routing | [Fan-out](#fan-out), [Fan-in](#fan-in), [Long edges](#long-edges), [Line jumps](#line-jumps) |
| Edge patterns | [Cycle](#cycle), [Self-loops](#self-loops), [Parallel edges](#parallel-edges), [Bidirectional edges](#bidirectional-edges) |
| Nodes and components | [Disconnected components](#disconnected-components), [Mixed sizes](#mixed-sizes), [Single node](#single-node), [Empty graph](#empty-graph) |
| Hardware | [Hardware groups](#hardware-groups), [Nested NUMA domains](#nested-numa-domains) |
| Logical views | [Overlapping memberships](#overlapping-memberships), [Aggregation](#aggregation), [Member detail](#member-detail) |
| C4 overview (PUML) | [System context](#system-context), [Gallery containers](#gallery-containers) |
| C4 components (PUML) | [CLI modules](#cli-modules), [Layout engine](#layout-engine), [Packages and features](#packages-and-features) |

Run each command from the repository root. Omit `-o` to get the geometry as JSON.
The gallery applies its own theme to unstyled graphs. The Rust and CLI commands export identical SVGs.
See the [rendering guide](guide.md#alignment-and-line-jumps) and [benchmarks](benchmarks.md).

## Service dependencies

Follow two requests across the API and worker paths from Gateway to Store.

[JSON input](../examples/input-json/01-services.json) · [Rust layout](../crates/topolayout/examples/services/main.rs) · [Rust drawing](../crates/topolayout/examples/services/draw.rs)

![Service dependencies](../examples/output-svg/01-services.json.svg)

```sh
cargo run --release --example services
cargo run --release --features render --example draw_services
cargo run --release --features cli -- layout examples/input-json/01-services.json -o services.svg
```

## Tree

Each parent sits over the midpoint of its children.

[JSON input](../examples/input-json/02-tree.json) · [Rust layout](../crates/topolayout/examples/tree/main.rs) · [Rust drawing](../crates/topolayout/examples/tree/draw.rs)

![Tree](../examples/output-svg/02-tree.json.svg)

```sh
cargo run --release --example tree
cargo run --release --features render --example draw_tree
cargo run --release --features cli -- layout examples/input-json/02-tree.json -o tree.svg
```

## Diamond

Two branches split at A and join at D.

[JSON input](../examples/input-json/03-diamond.json) · [Rust layout](../crates/topolayout/examples/diamond/main.rs) · [Rust drawing](../crates/topolayout/examples/diamond/draw.rs)

![Diamond](../examples/output-svg/03-diamond.json.svg)

```sh
cargo run --release --example diamond
cargo run --release --features render --example draw_diamond
cargo run --release --features cli -- layout examples/input-json/03-diamond.json -o diamond.svg
```

## Chain

Four nodes share a vertical centerline.

[JSON input](../examples/input-json/04-chain.json) · [Rust layout](../crates/topolayout/examples/chain/main.rs) · [Rust drawing](../crates/topolayout/examples/chain/draw.rs)

![Chain](../examples/output-svg/04-chain.json.svg)

```sh
cargo run --release --example chain
cargo run --release --features render --example draw_chain
cargo run --release --features cli -- layout examples/input-json/04-chain.json -o chain.svg
```

## Fan-out

Five outgoing edges share a trunk below A.

[JSON input](../examples/input-json/05-fan-out.json) · [Rust layout](../crates/topolayout/examples/fan_out/main.rs) · [Rust drawing](../crates/topolayout/examples/fan_out/draw.rs)

![Fan-out](../examples/output-svg/05-fan-out.json.svg)

```sh
cargo run --release --example fan_out
cargo run --release --features render --example draw_fan_out
cargo run --release --features cli -- layout examples/input-json/05-fan-out.json -o fan-out.svg
```

## Fan-in

Five incoming paths converge above F.

[JSON input](../examples/input-json/06-fan-in.json) · [Rust layout](../crates/topolayout/examples/fan_in/main.rs) · [Rust drawing](../crates/topolayout/examples/fan_in/draw.rs)

![Fan-in](../examples/output-svg/06-fan-in.json.svg)

```sh
cargo run --release --example fan_in
cargo run --release --features render --example draw_fan_in
cargo run --release --features cli -- layout examples/input-json/06-fan-in.json -o fan-in.svg
```

## Directed acyclic graph

A node can receive connections from multiple branches.

[JSON input](../examples/input-json/07-dag.json) · [Rust layout](../crates/topolayout/examples/dag/main.rs) · [Rust drawing](../crates/topolayout/examples/dag/draw.rs)

![Directed acyclic graph](../examples/output-svg/07-dag.json.svg)

```sh
cargo run --release --example dag
cargo run --release --features render --example draw_dag
cargo run --release --features cli -- layout examples/input-json/07-dag.json -o dag.svg
```

## Long edges

Edges that skip layers go around the central chain.

[JSON input](../examples/input-json/08-long-edges.json) · [Rust layout](../crates/topolayout/examples/long_edges/main.rs) · [Rust drawing](../crates/topolayout/examples/long_edges/draw.rs)

![Long edges](../examples/output-svg/08-long-edges.json.svg)

```sh
cargo run --release --example long_edges
cargo run --release --features render --example draw_long_edges
cargo run --release --features cli -- layout examples/input-json/08-long-edges.json -o long-edges.svg
```

## Cycle

Return paths run beside the main chain.

[JSON input](../examples/input-json/09-cycle.json) · [Rust layout](../crates/topolayout/examples/cycle/main.rs) · [Rust drawing](../crates/topolayout/examples/cycle/draw.rs)

![Cycle](../examples/output-svg/09-cycle.json.svg)

```sh
cargo run --release --example cycle
cargo run --release --features render --example draw_cycle
cargo run --release --features cli -- layout examples/input-json/09-cycle.json -o cycle.svg
```

## Self-loops

Each loop returns to a separate contact on its own node.

[JSON input](../examples/input-json/10-self-loops.json) · [Rust layout](../crates/topolayout/examples/self_loops/main.rs) · [Rust drawing](../crates/topolayout/examples/self_loops/draw.rs)

![Self-loops](../examples/output-svg/10-self-loops.json.svg)

```sh
cargo run --release --example self_loops
cargo run --release --features render --example draw_self_loops
cargo run --release --features cli -- layout examples/input-json/10-self-loops.json -o self-loops.svg
```

## Parallel edges

Several edges connect the same pair of nodes through separate ports.

[JSON input](../examples/input-json/11-parallel.json) · [Rust layout](../crates/topolayout/examples/parallel/main.rs) · [Rust drawing](../crates/topolayout/examples/parallel/draw.rs)

![Parallel edges](../examples/output-svg/11-parallel.json.svg)

```sh
cargo run --release --example parallel
cargo run --release --features render --example draw_parallel
cargo run --release --features cli -- layout examples/input-json/11-parallel.json -o parallel.svg
```

## Bidirectional edges

Separate arrowheads show the two directions between neighbors.

[JSON input](../examples/input-json/12-bidirectional.json) · [Rust layout](../crates/topolayout/examples/bidirectional/main.rs) · [Rust drawing](../crates/topolayout/examples/bidirectional/draw.rs)

![Bidirectional edges](../examples/output-svg/12-bidirectional.json.svg)

```sh
cargo run --release --example bidirectional
cargo run --release --features render --example draw_bidirectional
cargo run --release --features cli -- layout examples/input-json/12-bidirectional.json -o bidirectional.svg
```

## Disconnected components

A tree, a cycle and isolated nodes share a canvas.

[JSON input](../examples/input-json/13-disconnected.json) · [Rust layout](../crates/topolayout/examples/disconnected/main.rs) · [Rust drawing](../crates/topolayout/examples/disconnected/draw.rs)

![Disconnected components](../examples/output-svg/13-disconnected.json.svg)

```sh
cargo run --release --example disconnected
cargo run --release --features render --example draw_disconnected
cargo run --release --features cli -- layout examples/input-json/13-disconnected.json -o disconnected.svg
```

## Mixed sizes

Nodes retain their input widths and heights.

[JSON input](../examples/input-json/14-mixed-sizes.json) · [Rust layout](../crates/topolayout/examples/mixed_sizes/main.rs) · [Rust drawing](../crates/topolayout/examples/mixed_sizes/draw.rs)

![Mixed sizes](../examples/output-svg/14-mixed-sizes.json.svg)

```sh
cargo run --release --example mixed_sizes
cargo run --release --features render --example draw_mixed_sizes
cargo run --release --features cli -- layout examples/input-json/14-mixed-sizes.json -o mixed-sizes.svg
```

## Line jumps

Arcs distinguish crossings from connections in three dense layers.

[JSON input](../examples/input-json/15-crossings.json) · [Rust layout](../crates/topolayout/examples/crossings/main.rs) · [Rust drawing](../crates/topolayout/examples/crossings/draw.rs)

![Line jumps](../examples/output-svg/15-crossings.json.svg)

```sh
cargo run --release --example crossings
cargo run --release --features render --example draw_crossings
cargo run --release --features cli -- layout examples/input-json/15-crossings.json -o crossings.svg
```

## Hardware groups

Two NUMA domains face each other across a pair of reciprocal NPU links.

[JSON input](../examples/input-json/16-hardware.json) · [Rust layout](../crates/topolayout/examples/hardware/main.rs) · [Rust drawing](../crates/topolayout/examples/hardware/draw.rs)

![Hardware groups](../examples/output-svg/16-hardware.json.svg)

```sh
cargo run --release --example hardware
cargo run --release --features render --example draw_hardware
cargo run --release --features cli -- layout examples/input-json/16-hardware.json -o hardware.svg
```

## Nested NUMA domains

The layout aligns both NUMA domains automatically. One fixed port sets where the link leaves npu0.

[JSON input](../examples/input-json/17-numa.json) · [Rust layout](../crates/topolayout/examples/numa/main.rs) · [Rust drawing](../crates/topolayout/examples/numa/draw.rs)

![Nested NUMA domains](../examples/output-svg/17-numa.json.svg)

```sh
cargo run --release --example numa
cargo run --release --features render --example draw_numa
cargo run --release --features cli -- layout examples/input-json/17-numa.json -o numa.svg
```

## Overlapping memberships

Dashed regions show two logical sets. Both domains use one memory node.

[JSON input](../examples/input-json/18-memberships.json) · [Rust layout](../crates/topolayout/examples/memberships/main.rs) · [Rust drawing](../crates/topolayout/examples/memberships/draw.rs)

![Overlapping memberships](../examples/output-svg/18-memberships.json.svg)

```sh
cargo run --release --example memberships
cargo run --release --features render --example draw_memberships
cargo run --release --features cli -- layout examples/input-json/18-memberships.json -o memberships.svg
```

## Aggregation

Both sides start with the same graph. Only the right side [combines nodes and collapses the worker group](interface.md#aggregation-and-collapse).

[JSON input](../examples/input-json/19-aggregate.json) · [Rust layout](../crates/topolayout/examples/aggregate/main.rs) · [Rust drawing](../crates/topolayout/examples/aggregate/draw.rs)

![Aggregation](../examples/output-svg/19-aggregate.json.svg)

```sh
cargo run --release --example aggregate
cargo run --release --features render --example draw_aggregate
cargo run --release --features cli -- layout examples/input-json/19-aggregate.json -o aggregate.svg
```

## Communication channels

A sender connects to 44 channels. Each channel has a two-way link to its owner.

[JSON input](../examples/input-json/20-channels.json) · [Rust layout](../crates/topolayout/examples/channels/main.rs) · [Rust drawing](../crates/topolayout/examples/channels/draw.rs)

![Communication channels](../examples/output-svg/20-channels.json.svg)

```sh
cargo run --release --example channels
cargo run --release --features render --example draw_channels
cargo run --release --features cli -- layout examples/input-json/20-channels.json -o channels.svg
```

## Single node

The canvas contains one node and no routes.

[JSON input](../examples/input-json/21-single.json) · [Rust layout](../crates/topolayout/examples/single/main.rs) · [Rust drawing](../crates/topolayout/examples/single/draw.rs)

![Single node](../examples/output-svg/21-single.json.svg)

```sh
cargo run --release --example single
cargo run --release --features render --example draw_single
cargo run --release --features cli -- layout examples/input-json/21-single.json -o single.svg
```

## Empty graph

The CLI returns a zero-size canvas. The label below marks the empty result.

[JSON input](../examples/input-json/22-empty.json) · [Rust layout](../crates/topolayout/examples/empty/main.rs) · [Rust drawing](../crates/topolayout/examples/empty/draw.rs)

![Empty graph](../examples/output-svg/22-empty.json.svg)

```sh
cargo run --release --example empty
cargo run --release --features render --example draw_empty
cargo run --release --features cli -- layout examples/input-json/22-empty.json -o empty.svg
```

## Multi-GPU server

The two network adapters face each other across separate links. The input specifies group membership and spacing without fixing any coordinates or ports.

[JSON input](../examples/input-json/23-gpu-server.json) · [Rust layout](../crates/topolayout/examples/gpu_server/main.rs) · [Rust drawing](../crates/topolayout/examples/gpu_server/draw.rs)

![Multi-GPU server](../examples/output-svg/23-gpu-server.json.svg)

```sh
cargo run --release --example gpu_server
cargo run --release --features render --example draw_gpu_server
cargo run --release --features cli -- layout examples/input-json/23-gpu-server.json -o gpu-server.svg
```

## Deployment pipeline

The orange retry path runs from Canary back to Build. Arcs distinguish crossings from branches.

[JSON input](../examples/input-json/24-pipeline.json) · [Rust layout](../crates/topolayout/examples/pipeline/main.rs) · [Rust drawing](../crates/topolayout/examples/pipeline/draw.rs)

![Deployment pipeline](../examples/output-svg/24-pipeline.json.svg)

```sh
cargo run --release --example pipeline
cargo run --release --features render --example draw_pipeline
cargo run --release --features cli -- layout examples/input-json/24-pipeline.json -o pipeline.svg
```

## Worker pools

One diagram places two groups side by side. The left group shows all 12 workers. The right group combines them into three pools with `show_members` enabled. Each of its six paths maps back to four [original edges](interface.md#original-id-lookup).

[JSON input](../examples/input-json/25-worker-pools.json) · [Rust layout](../crates/topolayout/examples/worker_pools/main.rs) · [Rust drawing](../crates/topolayout/examples/worker_pools/draw.rs)

![Worker pools](../examples/output-svg/25-worker-pools.json.svg)

```sh
cargo run --release --example worker_pools
cargo run --release --features render --example draw_worker_pools
cargo run --release --features cli -- layout examples/input-json/25-worker-pools.json -o worker-pools.svg
```

## Built-in icons

The CPU and both GPUs use [built-in icons](guide.md#built-in-icons).

[JSON input](../examples/input-json/26-styled.json) · [Rust layout](../crates/topolayout/examples/styled/main.rs) · [Rust drawing](../crates/topolayout/examples/styled/draw.rs)

![Built-in icons](../examples/output-svg/26-styled.json.svg)

```sh
cargo run --release --example styled
cargo run --release --features render --example draw_styled
cargo run --release --features cli -- layout examples/input-json/26-styled.json -o styled.svg
```

## Member detail

Pool A and the collapsed Storage group use [`show_members`](interface.md#aggregation-and-collapse) to display their original nodes. Pool B keeps the default compact label. All three retain a single set of external connections.

[JSON input](../examples/input-json/27-member-detail.json) · [Rust layout](../crates/topolayout/examples/member_detail/main.rs) · [Rust drawing](../crates/topolayout/examples/member_detail/draw.rs)

![Member detail](../examples/output-svg/27-member-detail.json.svg)

```sh
cargo run --release --example member_detail
cargo run --release --features render --example draw_member_detail
cargo run --release --features cli -- layout examples/input-json/27-member-detail.json -o member-detail.svg
```

## Topolayout architecture

Follow each row from input to output. Green arrows show how the C API, JSON adapter, renderer and CLI frontend share the layout engine. Dashed arrows show which components go into the shared library and the command-line executable.

[JSON input](../examples/input-json/28-usage.json) · [Rust layout](../crates/topolayout/examples/usage/main.rs) · [Rust drawing](../crates/topolayout/examples/usage/draw.rs)

![Topolayout architecture](../examples/output-svg/28-usage.json.svg)

```sh
cargo run --release --example usage
cargo run --release --features render --example draw_usage
cargo run --release --features cli -- layout examples/input-json/28-usage.json -o usage.svg
```

## System context

The CLI, Rust SDK and C API serve different callers.

[PUML input](../examples/input-puml/01-system-context.puml)

![System context](../examples/output-svg/01-system-context.puml.svg)

```sh
cargo run --release --features cli -- layout examples/input-puml/01-system-context.puml
```

## Gallery containers

The Node.js generator builds the CLI with Cargo and runs it on each example.

[PUML input](../examples/input-puml/02-containers.puml)

![Gallery containers](../examples/output-svg/02-containers.puml.svg)

```sh
cargo run --release --features cli -- layout examples/input-puml/02-containers.puml
```

## CLI modules

The CLI parses input, requests a layout and renders the result.

[PUML input](../examples/input-puml/03-cli-components.puml)

![CLI modules](../examples/output-svg/03-cli-components.puml.svg)

```sh
cargo run --release --features cli -- layout examples/input-puml/03-cli-components.puml
```

## Layout engine

The engine assigns layers, routes edges and places labels.

[PUML input](../examples/input-puml/04-layout-components.puml)

![Layout engine](../examples/output-svg/04-layout-components.puml.svg)

```sh
cargo run --release --features cli -- layout examples/input-puml/04-layout-components.puml
```

## Packages and features

The CLI enables JSON and PNG in the Rust package. The separate C library needs only the JSON feature.

[PUML input](../examples/input-puml/05-topolayout-crates.puml)

![Packages and features](../examples/output-svg/05-topolayout-crates.puml.svg)

```sh
cargo run --release --features cli -- layout examples/input-puml/05-topolayout-crates.puml
```

See [Regenerate the gallery](guide.md#regenerate-the-gallery) to refresh the Rust examples and drawings.
