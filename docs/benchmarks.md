# Layout benchmarks

[Layout quality](#layout-quality) compares the geometry of the same public examples. [Runtime](#runtime) compares layout time on generated graphs. The three engines use orthogonal routing and the same node dimensions, node order and edge order for each input.

## Run examples

Each [example](../examples/input-json/) is one JSON request. The [runner](../benchmarks/examples.mjs) accepts any number of input files. With no files it runs every example. With no options it calls Topolayout once per input. Use Node.js 22 and Cargo from the repository root.

```sh
node benchmarks/examples.mjs
node benchmarks/examples.mjs --repeat 1000 examples/input-json/02-tree.json examples/input-json/16-hardware.json
```

Use one `--engine` option per engine. Shoal needs a recent stable Rust toolchain. For Pele, use a local copy of 1.13.0 as described under [Reproduce the comparisons](#reproduce-the-comparisons).

```sh
node benchmarks/examples.mjs --engine shoal --repeat 100 examples/input-json/20-channels.json
node --experimental-transform-types benchmarks/examples.mjs \
  --engine topolayout --engine shoal --engine pele \
  --pele local/pele --repeat 100 examples/input-json/02-tree.json
```

Each adapter reads the same input and prepares its own graph. Set `--repeat` to a positive integer. Only the calls to the layout engine count toward elapsed time. Pele changes its inputs, so its adapter restores the graph before each timed call. The runner draws the last result once in `target/layouts/<engine>/<example>.svg`.

Standard output is CSV with the case, engine, iteration count, total nanoseconds, mean nanoseconds and SVG path. The first call counts. These quick runs include no warm-up or CPU pinning. Use the full comparison below for controlled measurements.

| Adapter | Layout interface | Coverage |
|---|---|---|
| [Topolayout](../benchmarks/engines/topolayout.rs) | `Graph::layout_with` or `Graph::layout_view` | All JSON v1 examples, including line jumps. |
| [Shoal](../benchmarks/engines/shoal.rs) | `merman_layout_shoal::layout` | Orthogonal graphs and groups, including self-loops. |
| [Pele](../benchmarks/engines/pele.mjs) | `layered` or `compoundLayout` | Orthogonal graphs and groups without self-loops. |

Comparisons with Pele default to independent routes and a port spacing of 16 units. Explicit input options take precedence. Pele skips automatic bundling and self-loops. The external adapters draw their own routes. They skip requests for logical views, fixed ports, position constraints, grids or straight routing. The runner reports skipped cases on standard error.

## Layout quality

The [quality measurements](../benchmarks/baselines/quality.csv) cover 18 [JSON inputs](../examples/input-json/). The [comparison runner](../benchmarks/comparisons/quality.mjs) requests independent routes. It sets the node, rank, edge and port spacing to 60, 72, 16 and 16 layout units. Each engine chooses its own ports and routes.

### How to read the results

| Metric | Measurement |
|---|---|
| Node overlaps | Pairs of node rectangles whose interiors overlap. |
| Hits | Pairs of an edge and an unrelated node whose interior the edge enters. |
| Crossings | Intersections inside two perpendicular segments on different edges. |
| Marked | Crossings where either edge has a line jump at the intersection. These also count under Crossings. |
| Overlap | Total length of collinear segments shared by each pair of edges. |
| Bends | Changes between horizontal and vertical travel. |
| Length | Total path length over all edges, in layout units. |
| Area | Layout width times height, in square layout units. |

The [measurements](../benchmarks/comparisons/metrics.mjs) use the original polylines before rendering. Coordinates are rounded to six decimal places. Extra points on a straight segment do not change the counts. The renderer draws each engine's own routes and jump markers.

### Results by input

Pele handles self-loops in its renderer, so its layout result for that case is N/A. The README sums the other 17 inputs for all three engines and rounds totals to the nearest unit.

<!-- BEGIN benchmark: quality-by-input -->

| Input | Engine | Node overlaps | Hits | Crossings | Marked | Overlap | Bends | Length | Area |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 22-empty | topolayout | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 22-empty | Pele | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 22-empty | Shoal | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 21-single | topolayout | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1296 |
| 21-single | Pele | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3840 |
| 21-single | Shoal | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3840 |
| 04-chain | topolayout | 0 | 0 | 0 | 0 | 0 | 0 | 216 | 12960 |
| 04-chain | Pele | 0 | 0 | 0 | 0 | 0 | 0 | 216 | 36096 |
| 04-chain | Shoal | 0 | 0 | 0 | 0 | 0 | 0 | 216 | 36096 |
| 03-diamond | topolayout | 0 | 0 | 0 | 0 | 0 | 8 | 456 | 33264 |
| 03-diamond | Pele | 0 | 0 | 0 | 0 | 0 | 8 | 568 | 66528 |
| 03-diamond | Shoal | 0 | 0 | 0 | 0 | 0 | 8 | 568 | 66528 |
| 05-fan-out | topolayout | 0 | 0 | 0 | 0 | 0 | 8 | 900 | 60480 |
| 05-fan-out | Pele | 0 | 0 | 0 | 0 | 0 | 8 | 1200 | 109440 |
| 05-fan-out | Shoal | 0 | 0 | 0 | 0 | 0 | 8 | 1200 | 109440 |
| 06-fan-in | topolayout | 0 | 0 | 0 | 0 | 0 | 8 | 900 | 60480 |
| 06-fan-in | Pele | 0 | 0 | 0 | 0 | 0 | 8 | 1200 | 109440 |
| 06-fan-in | Shoal | 0 | 0 | 0 | 0 | 0 | 8 | 1200 | 109440 |
| 02-tree | topolayout | 0 | 0 | 0 | 0 | 0 | 12 | 780 | 81648 |
| 02-tree | Pele | 0 | 0 | 0 | 0 | 0 | 12 | 1008 | 148896 |
| 02-tree | Shoal | 0 | 0 | 0 | 0 | 0 | 12 | 1008 | 148896 |
| 07-dag | topolayout | 0 | 0 | 0 | 0 | 0 | 20 | 1116 | 82080 |
| 07-dag | Pele | 0 | 0 | 0 | 0 | 0 | 20 | 1396 | 153408 |
| 07-dag | Shoal | 0 | 0 | 0 | 0 | 0 | 20 | 1396 | 153408 |
| 08-long-edges | topolayout | 0 | 0 | 0 | 0 | 0 | 12 | 1442 | 39312 |
| 08-long-edges | Pele | 0 | 0 | 1 | 0 | 0 | 12 | 1674 | 111101.33 |
| 08-long-edges | Shoal | 0 | 0 | 0 | 0 | 0 | 8 | 1692 | 91744 |
| 09-cycle | topolayout | 0 | 0 | 0 | 0 | 0 | 8 | 1072 | 31824 |
| 09-cycle | Pele | 0 | 0 | 0 | 0 | 0 | 12 | 1315 | 86376 |
| 09-cycle | Shoal | 0 | 0 | 0 | 0 | 0 | 4 | 1224 | 83936 |
| 10-self-loops | topolayout | 0 | 0 | 0 | 0 | 0 | 8 | 376 | 17136 |
| 10-self-loops | Pele | N/A | N/A | N/A | N/A | N/A | N/A | N/A | N/A |
| 10-self-loops | Shoal | 0 | 0 | 0 | 0 | 0 | 8 | 352 | 33792 |
| 11-parallel | topolayout | 0 | 0 | 0 | 0 | 0 | 0 | 360 | 9072 |
| 11-parallel | Pele | 0 | 0 | 0 | 0 | 0 | 0 | 360 | 25344 |
| 11-parallel | Shoal | 0 | 0 | 0 | 0 | 0 | 0 | 720 | 39168 |
| 12-bidirectional | topolayout | 0 | 0 | 0 | 0 | 0 | 0 | 432 | 12960 |
| 12-bidirectional | Pele | 0 | 0 | 0 | 0 | 0 | 0 | 432 | 36096 |
| 12-bidirectional | Shoal | 0 | 0 | 0 | 0 | 0 | 0 | 864 | 56832 |
| 13-disconnected | topolayout | 0 | 0 | 0 | 0 | 0 | 8 | 602 | 109872 |
| 13-disconnected | Pele | 0 | 0 | 0 | 0 | 0 | 12 | 752 | 201432 |
| 13-disconnected | Shoal | 0 | 0 | 0 | 0 | 0 | 6 | 728 | 154344 |
| 14-mixed-sizes | topolayout | 0 | 0 | 0 | 0 | 0 | 8 | 1114 | 135000 |
| 14-mixed-sizes | Pele | 0 | 0 | 0 | 0 | 0 | 8 | 1094 | 135000 |
| 14-mixed-sizes | Shoal | 0 | 0 | 0 | 0 | 0 | 12 | 1101.67 | 135000 |
| 15-crossings | topolayout | 0 | 0 | 18 | 18 | 0 | 24 | 2805 | 61104 |
| 15-crossings | Pele | 0 | 0 | 12 | 0 | 168 | 24 | 3536 | 107712 |
| 15-crossings | Shoal | 0 | 0 | 12 | 0 | 224 | 24 | 4040 | 130560 |
| 16-hardware | topolayout | 0 | 0 | 0 | 0 | 0 | 12 | 1763 | 209664 |
| 16-hardware | Pele | 0 | 0 | 0 | 0 | 0 | 14 | 2416 | 264000 |
| 16-hardware | Shoal | 0 | 0 | 0 | 0 | 0 | 20 | 2330.67 | 197392 |
| 20-channels | topolayout | 0 | 0 | 0 | 0 | 0 | 262 | 263103.89 | 6609096 |
| 20-channels | Pele | 0 | 0 | 882 | 0 | 80938 | 300 | 380247.96 | 7464960 |
| 20-channels | Shoal | 0 | 0 | 2837 | 0 | 600204 | 528 | 701785.66 | 19637664 |

<!-- END benchmark: quality-by-input -->

Use the [44-channel graph](../examples/input-json/20-channels.json) and [nine-node graph](../examples/input-json/15-crossings.json) rows to compare crossings, line jumps and overlapping segments.

## Runtime

The [timing measurements](../benchmarks/baselines/timing.csv) report the median and nearest-rank P95. Tables show median milliseconds per layout. Topolayout and Shoal ran as Rust release builds. Pele ran in Node.js.

### Independent routes

<!-- BEGIN benchmark: independent-routes -->

| Graph | Nodes | Edges | topolayout (ms) | Pele (ms) | Shoal (ms) |
|---|---:|---:|---:|---:|---:|
| Binary tree | 10 | 9 | 0.010 | 0.036 | 0.031 |
| Binary tree | 30 | 29 | 0.030 | 0.103 | 0.074 |
| Binary tree | 50 | 49 | 0.050 | 0.144 | 0.148 |
| Binary tree | 100 | 99 | 0.105 | 0.270 | 0.332 |
| Binary tree | 200 | 199 | 0.271 | 0.470 | 0.781 |
| Binary tree | 500 | 499 | 0.761 | 1.140 | 2.179 |
| Binary tree | 1,000 | 999 | 1.821 | 3.375 | 4.675 |
| Branching DAG | 10 | 16 | 0.022 | 0.143 | 0.084 |
| Branching DAG | 30 | 56 | 0.167 | 0.742 | 0.613 |
| Branching DAG | 50 | 96 | 0.436 | 1.457 | 1.246 |
| Branching DAG | 100 | 196 | 1.429 | 1.871 | 3.286 |
| Branching DAG | 200 | 396 | 4.870 | 5.083 | 8.938 |
| Branching DAG | 500 | 996 | 33.575 | 18.652 | 65.283 |
| Branching DAG | 1,000 | 1,996 | 181.425 | 43.902 | 241.227 |
| Channel fan-in | 46 | 132 | 0.171 | 0.844 | 1.657 |
| Channel fan-in | 130 | 384 | 0.662 | 5.366 | 9.260 |
| Channel fan-in | 514 | 1,536 | 46.849 | 6.152 | 128.250 |
| Channel fan-out | 46 | 132 | 0.171 | 1.615 | 2.452 |
| Channel fan-out | 130 | 384 | 0.660 | 8.134 | 12.953 |
| Channel fan-out | 514 | 1,536 | 168.635 | 15.828 | 187.427 |
| Cyclic graph | 10 | 10 | 0.011 | 0.054 | 0.037 |
| Cyclic graph | 30 | 34 | 0.036 | 0.135 | 0.100 |
| Cyclic graph | 50 | 58 | 0.067 | 0.263 | 0.239 |
| Cyclic graph | 100 | 118 | 0.189 | 0.491 | 0.520 |
| Cyclic graph | 200 | 238 | 0.457 | 0.983 | 1.427 |
| Cyclic graph | 500 | 598 | 1.242 | 2.655 | 3.770 |
| Cyclic graph | 1,000 | 1,198 | 2.694 | 9.274 | 8.419 |
| Mixed channels | 46 | 144 | 0.194 | 2.381 | 2.766 |
| Mixed channels | 130 | 420 | 0.732 | 10.492 | 15.091 |
| Mixed channels | 514 | 1,682 | 168.707 | 27.019 | 188.848 |
| Random tree | 10 | 9 | 0.010 | 0.035 | 0.030 |
| Random tree | 30 | 29 | 0.031 | 0.104 | 0.073 |
| Random tree | 50 | 49 | 0.057 | 0.164 | 0.116 |
| Random tree | 100 | 99 | 0.149 | 0.278 | 0.315 |
| Random tree | 200 | 199 | 0.373 | 0.540 | 0.838 |
| Random tree | 500 | 499 | 1.033 | 1.296 | 2.517 |
| Random tree | 1,000 | 999 | 2.262 | 2.755 | 5.880 |

<!-- END benchmark: independent-routes -->

### Automatic bundling

Pele has no matching bus routing option. The channel graphs include two endpoints in addition to the channels.

<!-- BEGIN benchmark: automatic-bundling -->

| Graph | Nodes | Edges | topolayout (ms) | Pele (ms) | Shoal (ms) |
|---|---:|---:|---:|---:|---:|
| Channel fan-in | 46 | 132 | 0.175 | N/A | 1.485 |
| Channel fan-in | 130 | 384 | 0.644 | N/A | 7.299 |
| Channel fan-in | 514 | 1,536 | 46.210 | N/A | 90.985 |
| Channel fan-out | 46 | 132 | 0.173 | N/A | 2.025 |
| Channel fan-out | 130 | 384 | 0.638 | N/A | 10.220 |
| Channel fan-out | 514 | 1,536 | 148.524 | N/A | 112.183 |
| Mixed channels | 46 | 144 | 0.336 | N/A | 2.811 |
| Mixed channels | 130 | 420 | 2.096 | N/A | 14.978 |
| Mixed channels | 514 | 1,682 | 211.019 | N/A | 187.527 |

<!-- END benchmark: automatic-bundling -->

### Timing method

The [Rust generator](../benchmarks/src/input.rs) supplies the same ordered graph to all three engines. Nodes measure 96 by 40 units. The generator uses seed 42. Each worker runs on the same logical CPU with limits of 1 GiB of virtual address space, 60 seconds of CPU time and 90 seconds of wall time.

The [controller](../benchmarks/benchmark.py) runs two rounds in opposite engine order. Each engine starts a fresh process per graph and round. To warm up the JavaScript runtime on small graphs, all engines run the same number of warm-up calls for a given graph, using `max(50, ceil(100000 / (nodes + edges)))`. Each round then records 21 layout calls for a total of 42 samples per engine and graph.

The timer covers the layout call, including any line jumps the engine computes. It excludes process startup, input preparation, output conversion and rendering. The Pele adapter restores its mutable input before each call. The Rust workers also report graph construction, coordinate copying and allocation data separately. These fields are blank for Pele.

## Reproduce the comparisons

Run this command from the repository root on Linux. Use stable Rust 1.95 or later, Python 3, Git, a C compiler, util-linux and Node.js with TypeScript transformation and `module.registerHooks`.

```sh
bash benchmarks/run.sh
```

The runner uses `local/pele` and clones Pele 1.13.0 there if the directory is missing. Pass a source directory to use an existing checkout, such as `bash benchmarks/run.sh /path/to/pele`.

Each completed run prints its new output directory under `target/`. The runner then updates `benchmarks/baselines/quality.csv`, `benchmarks/baselines/timing.csv` and the marked result tables in `README.md` and this document. Use `--no-update` to keep the measurements only in the output directory.

```sh
bash benchmarks/run.sh --no-update
```

To print the Markdown tables for a saved run, pass its output directory to [tables.py](../benchmarks/comparisons/tables.py). This command uses the saved baseline.

```sh
python3 benchmarks/comparisons/tables.py benchmarks/baselines
```

| Output | Use |
|---|---|
| `comparison.md`, `topolayout/`, `pele/`, `shoal/` | Compare separate SVGs for each engine. |
| `quality.csv`, `alignment.csv` | Compare geometry and node alignment for the three engines on each input. |
| `timing.csv`, `samples.csv` | Inspect the timing distribution. |
| `integration.csv`, `crossing_timing.csv` | Compare native calls, CLI startup, cached layouts and line jumps. |
| `topology.csv`, `stress.csv` | Inspect synthetic networks and coverage of original IDs. |
| `regression.csv` | Compare SDK execution times with the commit in `BASELINE_REV`. |

For a cross-version comparison, set `BASELINE_REV` to a commit in the local Git history. By default the synthetic tests use independent routes as the reference and report shared trunks separately from other overlap. Set `BENCH_CPU` to choose an allowed CPU. By default the runner selects the highest available CPU number.

To measure downstream release builds, run `bash benchmarks/consumer.sh` after the main benchmark. It uses the cached Shoal dependency and writes the results to standard output.
