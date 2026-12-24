# How topolayout places nodes and routes edges

The [Rust SDK](../../crates/topolayout/src/lib.rs) maps names to insertion indices. Each layout keeps the indices of nodes and edges so that callers can associate geometry with their data. A projected view also supplies a map back to the original graph.

## Layers and placement

The [graph module](../../crates/topolayout/src/graph.rs) splits the graph into weakly connected components. It uses an iterative depth-first search to choose a temporary direction for cyclic edges. For connected hubs it compares two orientations by the number of reversed edges and the total layer span. Longest paths determine the layers. An edge that skips layers gets a dummy vertex in each intermediate layer.

The [layout solver](../../crates/topolayout/src/layout.rs) orders vertices by the barycenter of their neighbors and uses inversion counts to evaluate adjacent swaps. It subtracts the minimum spacing from target positions and merges intervals that violate the order. The mean of each interval sets its position.

[Alignment](../../crates/topolayout/src/layout/alignment.rs) centers parents above their children and keeps the main path of a long chain straight. The solver works from top to bottom. For horizontal layouts it swaps node dimensions before placement and transforms the output axes to restore the original sizes.

## Paths and crossings

[Routing](../../crates/topolayout/src/routing.rs) assigns ports on node boundaries. Horizontal segments use channels between layers. A vertical segment can follow the position of a dummy vertex. The solver increases a layer gap when routes need more space. It restores the original edge directions in the result.

[Channels](../../crates/topolayout/src/routing/channels.rs) let compatible branches share a port and bend height. When two orders have equal crossing costs, the router prefers the one that uses fewer channels. Each edge retains a complete path.

[Line jumps](../../crates/topolayout/src/routing/jumps.rs) use a sweep over the final polylines. The sweep splits collinear segments at endpoints to distinguish a branch from a crossing. A bounding box tree locates nearby obstacles. The renderer uses the resulting arc or gap instructions without changing the path points. See the [line jump example](../gallery.md#line-jumps).

## Groups and constraints

The [compound solver](../../crates/topolayout/src/compound.rs) finds the nearest common container of each pair of endpoints. It measures groups from the leaves up and converts coordinates to the global canvas from the root down. Group entry and exit points reserve space for internal routes.

For [reciprocal links between sibling groups](../../crates/topolayout/src/compound/peers.rs), the solver can place connected devices face to face. Shared terminals align with the gap. Blocked exits, conflicting orders, explicit ports and position constraints can force a return to ordinary layered placement. See the [hardware example](../gallery.md#hardware-groups).

[Constraints](../../crates/topolayout/src/layout/constraints.rs) combine alignment sets by axis, propagate bounds along ordering rules and move eligible sets to resolve overlaps. The [path router](../../crates/topolayout/src/routing/path.rs) tries right-angle bends before it searches a grid of rectangle boundaries. The search can use up to two million points. A failed route returns `Unroutable`.

## Views and reuse

[Projection](../../crates/topolayout/src/view/projection.rs) maps collapsed groups and aggregates to visible nodes. It records internal edges and merges external edges with matching endpoints, ports and classes. The [view module](../../crates/topolayout/src/view/mod.rs) places membership markers, builds background regions and identifies shared path segments.

A [layout session](../../crates/topolayout/src/layout/incremental.rs) keeps one generation of component results. Unchanged components can reuse their geometry. Both full and cached layouts use the same [packing rules](../../crates/topolayout/src/layout/packing.rs).

The layered method draws on *Methods for Visual Understanding of Hierarchical System Structures* by Sugiyama, Tagawa and Toda. [Pele](https://github.com/obsidianmd/pele/tree/1.13.0/src/layout) informed the design of ports and routing. The [benchmarks](../benchmarks.md) compare their output.
