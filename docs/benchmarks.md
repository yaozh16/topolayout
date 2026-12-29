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

| Input | Engine | Node overlaps | Hits | Crossings | Marked | Overlap | Bends | Length | Area |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 22-empty | topolayout | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 22-empty | Pele | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 22-empty | Shoal | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 21-single | topolayout | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3840 |
| 21-single | Pele | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3840 |
| 21-single | Shoal | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 3840 |
| 04-chain | topolayout | 0 | 0 | 0 | 0 | 0 | 0 | 216 | 36096 |
| 04-chain | Pele | 0 | 0 | 0 | 0 | 0 | 0 | 216 | 36096 |
| 04-chain | Shoal | 0 | 0 | 0 | 0 | 0 | 0 | 216 | 36096 |
| 03-diamond | topolayout | 0 | 0 | 0 | 0 | 0 | 8 | 568 | 66528 |
| 03-diamond | Pele | 0 | 0 | 0 | 0 | 0 | 8 | 568 | 66528 |
| 03-diamond | Shoal | 0 | 0 | 0 | 0 | 0 | 8 | 568 | 66528 |
| 05-fan-out | topolayout | 0 | 0 | 0 | 0 | 0 | 8 | 1200 | 109440 |
| 05-fan-out | Pele | 0 | 0 | 0 | 0 | 0 | 8 | 1200 | 109440 |
| 05-fan-out | Shoal | 0 | 0 | 0 | 0 | 0 | 8 | 1200 | 109440 |
| 06-fan-in | topolayout | 0 | 0 | 0 | 0 | 0 | 8 | 1200 | 109440 |
| 06-fan-in | Pele | 0 | 0 | 0 | 0 | 0 | 8 | 1200 | 109440 |
| 06-fan-in | Shoal | 0 | 0 | 0 | 0 | 0 | 8 | 1200 | 109440 |
| 02-tree | topolayout | 0 | 0 | 0 | 0 | 0 | 12 | 1008 | 148896 |
| 02-tree | Pele | 0 | 0 | 0 | 0 | 0 | 12 | 1008 | 148896 |
| 02-tree | Shoal | 0 | 0 | 0 | 0 | 0 | 12 | 1008 | 148896 |
| 07-dag | topolayout | 0 | 0 | 0 | 0 | 0 | 20 | 1388 | 153408 |
| 07-dag | Pele | 0 | 0 | 0 | 0 | 0 | 20 | 1396 | 153408 |
| 07-dag | Shoal | 0 | 0 | 0 | 0 | 0 | 20 | 1396 | 153408 |
| 08-long-edges | topolayout | 0 | 0 | 0 | 0 | 0 | 12 | 1592 | 70272 |
| 08-long-edges | Pele | 0 | 0 | 1 | 0 | 0 | 12 | 1674 | 111101.33 |
| 08-long-edges | Shoal | 0 | 0 | 0 | 0 | 0 | 8 | 1692 | 91744 |
| 09-cycle | topolayout | 0 | 0 | 0 | 0 | 0 | 8 | 1184 | 62464 |
| 09-cycle | Pele | 0 | 0 | 0 | 0 | 0 | 12 | 1315 | 86376 |
| 09-cycle | Shoal | 0 | 0 | 0 | 0 | 0 | 4 | 1224 | 83936 |
| 10-self-loops | topolayout | 0 | 0 | 0 | 0 | 0 | 8 | 384 | 33792 |
| 10-self-loops | Pele | N/A | N/A | N/A | N/A | N/A | N/A | N/A | N/A |
| 10-self-loops | Shoal | 0 | 0 | 0 | 0 | 0 | 8 | 352 | 33792 |
| 11-parallel | topolayout | 0 | 0 | 0 | 0 | 0 | 0 | 360 | 25344 |
| 11-parallel | Pele | 0 | 0 | 0 | 0 | 0 | 0 | 360 | 25344 |
| 11-parallel | Shoal | 0 | 0 | 0 | 0 | 0 | 0 | 720 | 39168 |
| 12-bidirectional | topolayout | 0 | 0 | 0 | 0 | 0 | 0 | 432 | 36096 |
| 12-bidirectional | Pele | 0 | 0 | 0 | 0 | 0 | 0 | 432 | 36096 |
| 12-bidirectional | Shoal | 0 | 0 | 0 | 0 | 0 | 0 | 864 | 56832 |
| 13-disconnected | topolayout | 0 | 0 | 0 | 0 | 0 | 8 | 708 | 154336 |
| 13-disconnected | Pele | 0 | 0 | 0 | 0 | 0 | 12 | 752 | 201432 |
| 13-disconnected | Shoal | 0 | 0 | 0 | 0 | 0 | 6 | 728 | 154344 |
| 14-mixed-sizes | topolayout | 0 | 0 | 0 | 0 | 0 | 8 | 1114 | 135000 |
| 14-mixed-sizes | Pele | 0 | 0 | 0 | 0 | 0 | 8 | 1094 | 135000 |
| 14-mixed-sizes | Shoal | 0 | 0 | 0 | 0 | 0 | 12 | 1101.67 | 135000 |
| 15-crossings | topolayout | 0 | 0 | 18 | 18 | 0 | 24 | 3632 | 114240 |
| 15-crossings | Pele | 0 | 0 | 12 | 0 | 168 | 24 | 3536 | 107712 |
| 15-crossings | Shoal | 0 | 0 | 12 | 0 | 224 | 24 | 4040 | 130560 |
| 16-hardware | topolayout | 0 | 0 | 0 | 0 | 0 | 12 | 1840 | 251200 |
| 16-hardware | Pele | 0 | 0 | 0 | 0 | 0 | 14 | 2416 | 264000 |
| 16-hardware | Shoal | 0 | 0 | 0 | 0 | 0 | 20 | 2330.67 | 197392 |
| 20-channels | topolayout | 0 | 0 | 0 | 0 | 0 | 264 | 302943.2 | 8219232 |
| 20-channels | Pele | 0 | 0 | 882 | 0 | 80938 | 300 | 380247.96 | 7464960 |
| 20-channels | Shoal | 0 | 0 | 2837 | 0 | 600204 | 528 | 701785.66 | 19637664 |

The [44-channel graph](../examples/input-json/20-channels.json) accounts for 882 of Pele's 895 crossings and 2,837 of Shoal's 2,849. On the [nine-node graph](../examples/input-json/15-crossings.json), topolayout has more crossings, marks all 18 with line jumps and has no overlapping segments.

## Runtime

The [timing measurements](../benchmarks/baselines/timing.csv) report the median and nearest-rank P95. Tables show median milliseconds per layout. Topolayout and Shoal ran as Rust release builds. Pele ran in Node.js.

### Independent routes

| Graph | Nodes | Edges | topolayout (ms) | Pele (ms) | Shoal (ms) |
|---|---:|---:|---:|---:|---:|
| Binary tree | 10 | 9 | 0.010 | 0.036 | 0.031 |
| Binary tree | 30 | 29 | 0.030 | 0.102 | 0.074 |
| Binary tree | 50 | 49 | 0.050 | 0.156 | 0.146 |
| Binary tree | 100 | 99 | 0.104 | 0.272 | 0.329 |
| Binary tree | 200 | 199 | 0.276 | 0.478 | 0.853 |
| Binary tree | 500 | 499 | 0.784 | 1.132 | 2.226 |
| Binary tree | 1,000 | 999 | 1.830 | 3.386 | 4.777 |
| Branching DAG | 10 | 16 | 0.023 | 0.141 | 0.084 |
| Branching DAG | 30 | 56 | 0.168 | 0.749 | 0.586 |
| Branching DAG | 50 | 96 | 0.443 | 1.474 | 1.257 |
| Branching DAG | 100 | 196 | 1.432 | 1.848 | 3.284 |
| Branching DAG | 200 | 396 | 4.858 | 5.192 | 9.015 |
| Branching DAG | 500 | 996 | 32.693 | 18.837 | 65.075 |
| Branching DAG | 1,000 | 1,996 | 175.798 | 43.493 | 243.720 |
| Channel fan-in | 46 | 132 | 0.172 | 0.842 | 1.674 |
| Channel fan-in | 130 | 384 | 0.670 | 5.480 | 9.220 |
| Channel fan-in | 514 | 1,536 | 47.702 | 6.454 | 129.558 |
| Channel fan-out | 46 | 132 | 0.172 | 1.624 | 2.447 |
| Channel fan-out | 130 | 384 | 0.673 | 8.256 | 13.046 |
| Channel fan-out | 514 | 1,536 | 169.887 | 16.233 | 187.880 |
| Cyclic graph | 10 | 10 | 0.011 | 0.057 | 0.038 |
| Cyclic graph | 30 | 34 | 0.035 | 0.143 | 0.102 |
| Cyclic graph | 50 | 58 | 0.067 | 0.263 | 0.238 |
| Cyclic graph | 100 | 118 | 0.189 | 0.483 | 0.509 |
| Cyclic graph | 200 | 238 | 0.460 | 1.009 | 1.420 |
| Cyclic graph | 500 | 598 | 1.257 | 2.693 | 3.721 |
| Cyclic graph | 1,000 | 1,198 | 2.713 | 8.860 | 8.605 |
| Mixed channels | 46 | 144 | 0.198 | 2.420 | 2.799 |
| Mixed channels | 130 | 420 | 0.749 | 10.529 | 16.171 |
| Mixed channels | 514 | 1,682 | 170.515 | 27.893 | 194.653 |
| Random tree | 10 | 9 | 0.010 | 0.038 | 0.030 |
| Random tree | 30 | 29 | 0.033 | 0.100 | 0.074 |
| Random tree | 50 | 49 | 0.095 | 0.159 | 0.117 |
| Random tree | 100 | 99 | 0.150 | 0.275 | 0.316 |
| Random tree | 200 | 199 | 0.370 | 0.548 | 0.853 |
| Random tree | 500 | 499 | 1.049 | 1.307 | 2.494 |
| Random tree | 1,000 | 999 | 2.270 | 2.820 | 5.870 |

### Automatic bundling

Pele has no matching bus routing option. The channel graphs include two endpoints in addition to the channels.

| Graph | Nodes | Edges | topolayout (ms) | Pele (ms) | Shoal (ms) |
|---|---:|---:|---:|---:|---:|
| Channel fan-in | 46 | 132 | 0.180 | N/A | 1.468 |
| Channel fan-in | 130 | 384 | 0.651 | N/A | 7.362 |
| Channel fan-in | 514 | 1,536 | 46.477 | N/A | 92.237 |
| Channel fan-out | 46 | 132 | 0.175 | N/A | 2.033 |
| Channel fan-out | 130 | 384 | 0.650 | N/A | 10.837 |
| Channel fan-out | 514 | 1,536 | 148.911 | N/A | 116.148 |
| Mixed channels | 46 | 144 | 0.334 | N/A | 2.822 |
| Mixed channels | 130 | 420 | 2.123 | N/A | 15.102 |
| Mixed channels | 514 | 1,682 | 212.668 | N/A | 189.789 |

### Timing method

The [Rust generator](../benchmarks/src/input.rs) supplies the same ordered graph to all three engines. Nodes measure 96 by 40 units. The generator uses seed 42. Each worker runs on the same logical CPU with limits of 1 GiB of virtual address space, 60 seconds of CPU time and 90 seconds of wall time.

The [controller](../benchmarks/benchmark.py) runs two rounds in opposite engine order. Each engine starts a fresh process per graph and round. To warm up the JavaScript runtime on small graphs, all engines run the same number of warm-up calls for a given graph, using `max(50, ceil(100000 / (nodes + edges)))`. Each round then records 21 layout calls for a total of 42 samples per engine and graph.

The timer covers the layout call, including any line jumps the engine computes. It excludes process startup, input preparation, output conversion and rendering. The Pele adapter restores its mutable input before each call. The Rust workers also report graph construction, coordinate copying and allocation data separately. These fields are blank for Pele.

## Reproduce the comparisons

Run these commands from the repository root on Linux. Use stable Rust 1.95 or later, Python 3, a C compiler, util-linux and Node.js with TypeScript transformation and `module.registerHooks`.

```sh
git clone --depth 1 --branch 1.13.0 https://github.com/obsidianmd/pele.git local/pele
bash benchmarks/run.sh local/pele
```

The runner prints the new output directory under `target/`. Each run has its own directory. To print the Markdown tables for a run, pass its output directory to [tables.py](../benchmarks/comparisons/tables.py). This command uses the latest results in the repository.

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
