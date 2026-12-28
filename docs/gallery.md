# Layout gallery

| Category | Examples |
|---|---|
| Applications | [Service dependencies](#service-dependencies), [Communication channels](#communication-channels), [Multi-GPU server](#multi-gpu-server), [Deployment pipeline](#deployment-pipeline), [Worker pools](#worker-pools), [Built-in icons](#built-in-icons) |
| Graph shapes | [Tree](#tree), [Diamond](#diamond), [Chain](#chain), [Directed acyclic graph](#directed-acyclic-graph) |
| Routing | [Fan-out](#fan-out), [Fan-in](#fan-in), [Long edges](#long-edges), [Line jumps](#line-jumps) |
| Edge patterns | [Cycle](#cycle), [Self-loops](#self-loops), [Parallel edges](#parallel-edges), [Bidirectional edges](#bidirectional-edges) |
| Nodes and components | [Disconnected components](#disconnected-components), [Mixed sizes](#mixed-sizes), [Single node](#single-node), [Empty graph](#empty-graph) |
| Hardware | [Hardware groups](#hardware-groups), [Nested NUMA domains](#nested-numa-domains) |
| Logical views | [Overlapping memberships](#overlapping-memberships), [Aggregation](#aggregation), [Member detail](#member-detail) |
| C4 overview (PUML) | [System context](#system-context), [Gallery containers](#gallery-containers) |
| C4 components (PUML) | [CLI modules](#cli-modules), [Layout engine](#layout-engine), [Crate dependencies](#crate-dependencies) |

Run each command from the repository root. Omit `-o` to get the geometry as JSON.
See the [rendering guide](guide.md#alignment-and-line-jumps) and [benchmarks](benchmarks.md).

## Service dependencies

Follow two requests across the API and worker paths from Gateway to Store.

[JSON input](../examples/input-json/01-services.json)

![Service dependencies](../examples/output-svg/01-services.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/01-services.json
```

## Tree

Each parent sits over the midpoint of its children.

[JSON input](../examples/input-json/02-tree.json)

![Tree](../examples/output-svg/02-tree.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/02-tree.json
```

## Diamond

Two branches split at A and join at D.

[JSON input](../examples/input-json/03-diamond.json)

![Diamond](../examples/output-svg/03-diamond.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/03-diamond.json
```

## Chain

Four nodes share a vertical centerline.

[JSON input](../examples/input-json/04-chain.json)

![Chain](../examples/output-svg/04-chain.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/04-chain.json
```

## Fan-out

Five outgoing edges share a trunk below A.

[JSON input](../examples/input-json/05-fan-out.json)

![Fan-out](../examples/output-svg/05-fan-out.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/05-fan-out.json
```

## Fan-in

Five incoming paths converge above F.

[JSON input](../examples/input-json/06-fan-in.json)

![Fan-in](../examples/output-svg/06-fan-in.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/06-fan-in.json
```

## Directed acyclic graph

A node can receive connections from multiple branches.

[JSON input](../examples/input-json/07-dag.json)

![Directed acyclic graph](../examples/output-svg/07-dag.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/07-dag.json
```

## Long edges

Edges that skip layers go around the central chain.

[JSON input](../examples/input-json/08-long-edges.json)

![Long edges](../examples/output-svg/08-long-edges.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/08-long-edges.json
```

## Cycle

Return paths run beside the main chain.

[JSON input](../examples/input-json/09-cycle.json)

![Cycle](../examples/output-svg/09-cycle.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/09-cycle.json
```

## Self-loops

Each loop returns to a separate contact on its own node.

[JSON input](../examples/input-json/10-self-loops.json)

![Self-loops](../examples/output-svg/10-self-loops.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/10-self-loops.json
```

## Parallel edges

Several edges connect the same pair of nodes through separate ports.

[JSON input](../examples/input-json/11-parallel.json)

![Parallel edges](../examples/output-svg/11-parallel.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/11-parallel.json
```

## Bidirectional edges

Separate arrowheads show the two directions between neighbors.

[JSON input](../examples/input-json/12-bidirectional.json)

![Bidirectional edges](../examples/output-svg/12-bidirectional.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/12-bidirectional.json
```

## Disconnected components

A tree, a cycle and isolated nodes share a canvas.

[JSON input](../examples/input-json/13-disconnected.json)

![Disconnected components](../examples/output-svg/13-disconnected.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/13-disconnected.json
```

## Mixed sizes

Nodes retain their input widths and heights.

[JSON input](../examples/input-json/14-mixed-sizes.json)

![Mixed sizes](../examples/output-svg/14-mixed-sizes.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/14-mixed-sizes.json
```

## Line jumps

Arcs distinguish crossings from connections in three dense layers.

[JSON input](../examples/input-json/15-crossings.json)

![Line jumps](../examples/output-svg/15-crossings.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/15-crossings.json
```

## Hardware groups

Two NUMA domains face each other across a pair of reciprocal NPU links.

[JSON input](../examples/input-json/16-hardware.json)

![Hardware groups](../examples/output-svg/16-hardware.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/16-hardware.json
```

## Nested NUMA domains

The layout aligns both NUMA domains automatically. One fixed port sets where the link leaves npu0.

[JSON input](../examples/input-json/17-numa.json)

![Nested NUMA domains](../examples/output-svg/17-numa.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/17-numa.json
```

## Overlapping memberships

Dashed regions show two logical sets. Both domains use one memory node.

[JSON input](../examples/input-json/18-memberships.json)

![Overlapping memberships](../examples/output-svg/18-memberships.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/18-memberships.json
```

## Aggregation

Both sides start with the same graph. Only the right side [combines nodes and collapses the worker group](interface.md#aggregation-and-collapse).

[JSON input](../examples/input-json/19-aggregate.json)

![Aggregation](../examples/output-svg/19-aggregate.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/19-aggregate.json
```

## Communication channels

A sender connects to 44 channels. Each channel has a two-way link to its owner.

[JSON input](../examples/input-json/20-channels.json)

![Communication channels](../examples/output-svg/20-channels.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/20-channels.json
```

## Single node

The canvas contains one node and no routes.

[JSON input](../examples/input-json/21-single.json)

![Single node](../examples/output-svg/21-single.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/21-single.json
```

## Empty graph

The CLI returns a zero-size canvas. The label below marks the empty result.

[JSON input](../examples/input-json/22-empty.json)

![Empty graph](../examples/output-svg/22-empty.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/22-empty.json
```

## Multi-GPU server

The two network adapters face each other across separate links. The input specifies group membership and spacing without fixing any coordinates or ports.

[Draw the same SVG in Rust](../crates/topolayout-render/examples/draw_gpu_server.rs) with `cargo run --release -p topolayout-render --example draw_gpu_server`.

[Inspect the layout](../crates/topolayout/examples/gpu_server.rs) with `cargo run --release --example gpu_server`.

[JSON input](../examples/input-json/23-gpu-server.json)

![Multi-GPU server](../examples/output-svg/23-gpu-server.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/23-gpu-server.json -o gpu-server.svg
```

## Deployment pipeline

The orange retry path runs from Canary back to Build. Arcs distinguish crossings from branches.

[Draw the same SVG in Rust](../crates/topolayout-render/examples/draw_pipeline.rs) with `cargo run --release -p topolayout-render --example draw_pipeline`.

[Inspect the layout](../crates/topolayout/examples/pipeline.rs) with `cargo run --release --example pipeline`.

[JSON input](../examples/input-json/24-pipeline.json)

![Deployment pipeline](../examples/output-svg/24-pipeline.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/24-pipeline.json -o pipeline.svg
```

## Worker pools

One diagram places two groups side by side. The left group shows all 12 workers. The right group combines them into three pools with `show_members` enabled. Each of its six paths maps back to four [original edges](interface.md#original-id-lookup).

[Draw the same SVG in Rust](../crates/topolayout-render/examples/draw_worker_pools.rs) with `cargo run --release -p topolayout-render --example draw_worker_pools`.

[Inspect the layout](../crates/topolayout/examples/worker_pools.rs) with `cargo run --release --example worker_pools`.

[JSON input](../examples/input-json/25-worker-pools.json)

![Worker pools](../examples/output-svg/25-worker-pools.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/25-worker-pools.json -o worker-pools.svg
```

## Built-in icons

The CPU and both GPUs use [built-in icons](guide.md#built-in-icons).

[Draw the same SVG in Rust](../crates/topolayout-render/examples/styled.rs) with `cargo run --release -p topolayout-render --example styled`.

[JSON input](../examples/input-json/26-styled.json)

![Built-in icons](../examples/output-svg/26-styled.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/26-styled.json -o hardware.svg
```

## Member detail

Pool A and the collapsed Storage group use [`show_members`](interface.md#aggregation-and-collapse) to display their original nodes. Pool B keeps the default compact label. All three retain a single set of external connections.

[JSON input](../examples/input-json/27-member-detail.json)

![Member detail](../examples/output-svg/27-member-detail.json.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-json/27-member-detail.json -o member-detail.svg
```

## System context

The CLI, Rust SDK and C API serve different callers.

[PUML input](../examples/input-puml/01-system-context.puml)

![System context](../examples/output-svg/01-system-context.puml.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-puml/01-system-context.puml
```

## Gallery containers

The Node.js generator builds the CLI with Cargo and runs it on each example.

[PUML input](../examples/input-puml/02-containers.puml)

![Gallery containers](../examples/output-svg/02-containers.puml.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-puml/02-containers.puml
```

## CLI modules

The CLI parses input, requests a layout and renders the result.

[PUML input](../examples/input-puml/03-cli-components.puml)

![CLI modules](../examples/output-svg/03-cli-components.puml.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-puml/03-cli-components.puml
```

## Layout engine

The engine assigns layers, routes edges and places labels.

[PUML input](../examples/input-puml/04-layout-components.puml)

![Layout engine](../examples/output-svg/04-layout-components.puml.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-puml/04-layout-components.puml
```

## Crate dependencies

The CLI and C library share the JSON adapter and the Rust layout engine.

[PUML input](../examples/input-puml/05-topolayout-crates.puml)

![Crate dependencies](../examples/output-svg/05-topolayout-crates.puml.svg)

```sh
cargo run --release -p topolayout-cli -- layout examples/input-puml/05-topolayout-crates.puml
```

Regenerate this page and the SVGs with `node scripts/gallery/generate.mjs`.
