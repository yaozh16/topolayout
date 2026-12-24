# Layout benchmarks

The [gallery](gallery.md) shows individual Topolayout layouts. The benchmarks compare geometry with Pele and runtime with Shoal. Only the benchmark workspace needs those engines.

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

The external adapters draw their native routes without Topolayout line jumps. They skip requests for logical views, fixed ports, position constraints, grids or straight routing. The runner reports skipped cases on standard error.

## Layout quality

The [geometry baseline](../benchmarks/baselines/quality.csv) records 18 cases at commit `4a858a3`. Each case uses a [public input](../examples/input-json/). The [Pele adapter](../benchmarks/comparisons/pele.mjs) maps the file names to the original case IDs in the CSV.

| Example | Metric | Topolayout | Pele 1.13.0 |
|---|---|---:|---:|
| [Tree](../examples/output-svg/02-tree.json.svg) | Total path length | 1056 | 1008 |
| [Long edges](../examples/output-svg/08-long-edges.json.svg) | Crossings | 0 | 1 |
| [Cycle](../examples/output-svg/09-cycle.json.svg) | Bends | 8 | 12 |
| [Line jumps](../examples/output-svg/15-crossings.json.svg) | Crossings | 18 | 12 |
| [Line jumps](../examples/output-svg/15-crossings.json.svg) | Collinear overlap length | 0 | 168 |
| [Hardware groups](../examples/output-svg/16-hardware.json.svg) | Bends | 12 | 14 |
| [Hardware groups](../examples/output-svg/16-hardware.json.svg) | Total path length | 1872 | 2416 |
| [44 channels](../examples/output-svg/20-channels.json.svg) | Crossings | 0 | 882 |

The [hardware input](../examples/input-json/16-hardware.json) has two NUMA domains, eight devices and ten edges. The engines use the same node sizes, group membership and edge order. Topolayout places the NPUs on the same rank. The links between them run in opposite directions across the gap. Each engine produces zero crossings.

The comparison calls Pele's `layered` or `compoundLayout` function directly. Each engine chooses its own ports and routes. The self-loop case has only a Topolayout result because Pele handles loops in its renderer.

The tool rounds coordinates to six decimal places. A crossing occurs when perpendicular segments from different edges intersect inside both segments. Overlap length counts collinear overlap for each pair of segments, including shared trunks. Total path length counts shared segments once per edge. Line jumps change the drawing and leave the measured polylines intact.

## Runtime

The [timing baseline](../benchmarks/baselines/timing.csv) comes from commit `e73134b` on a Linux AArch64 VM with Rust 1.100.1. The figures are medians for single-threaded release builds.

| Graph | Bundling | Topolayout | Shoal 0.12.1 |
|---|---|---:|---:|
| 44 channels | Auto | 91.80 µs | 2016.62 µs |
| 44 channels | Off | 93.02 µs | 2441.41 µs |
| Branching graph with 1,000 nodes | Off | 10.71 ms | 250.42 ms |

Both engines use identical ordered inputs and orthogonal routing. The controller pins each process to the same logical CPU. It runs the engines in opposite orders over two rounds. Each process makes three warm-up calls and 21 measured calls. Each timing series contains 42 samples. The summary includes the median and nearest-rank P95.

Layout time excludes graph construction, coordinate copying, result destruction, file I/O and rendering. A separate process measures allocations and peak heap growth. The runner limits each measurement process to 512 MiB of address space, 60 seconds of CPU time and 90 seconds of wall time.

## Reproduce the comparisons

Run these commands from the repository root on Linux. Use stable Rust 1.95 or later, Python 3, a C compiler, util-linux and Node.js 22.23.1 or a compatible version with TypeScript transformation and `module.registerHooks`.

```sh
git clone --depth 1 --branch 1.13.0 https://github.com/obsidianmd/pele.git local/pele
BASELINE_REV=3932ff1 bash benchmarks/run.sh local/pele
```

The runner prints the new output directory under `target/`. Each run has its own directory. The tracked baselines stay unchanged.

| Output | Use |
|---|---|
| `comparison.md`, `topolayout/`, `pele/` | Compare separate SVGs for each engine. |
| `quality.csv`, `alignment.csv` | Inspect geometry and compare four cases with [coordinates from 7e0a6ea](../benchmarks/baselines/geometry-7e0a6ea.json). |
| `timing.csv`, `samples.csv`, `environment.json` | Inspect the timing distribution and measurement environment. |
| `integration.csv`, `crossing_timing.csv` | Compare native calls, CLI startup, cached layouts and line jumps. |
| `topology.csv`, `stress.csv` | Inspect synthetic networks and coverage of original IDs. |
| `regression.csv` | Compare SDK execution times with the commit in `BASELINE_REV`. |

The baseline commit must exist in the local Git history. Omit `BASELINE_REV` to skip cross-version timing and use independent routes as the synthetic reference. Set `BENCH_CPU` to choose an allowed CPU. By default the runner selects the highest available CPU number.

To measure downstream release builds, run `bash benchmarks/consumer.sh` after the main benchmark. It uses the cached Shoal dependency and writes the results to standard output.
