# [![topolayout · Graph layout for Rust](https://raw.githubusercontent.com/yaozh16/topolayout/main/docs/assets/topolayout.svg)](#quick-start)

<p align="center">
  <a href="https://crates.io/crates/topolayout"><img alt="crates.io" src="https://img.shields.io/crates/v/topolayout?style=flat-square&amp;labelColor=10233c&amp;color=53e4c5&amp;logo=rust&amp;logoColor=white"></a>
  <a href="https://docs.rs/topolayout/latest/topolayout/"><img alt="docs.rs API" src="https://img.shields.io/badge/docs.rs-API-89b9ff?style=flat-square&amp;labelColor=10233c"></a>
  <a href="https://github.com/yaozh16/topolayout#quick-start"><img alt="Minimum supported Rust version" src="https://img.shields.io/crates/msrv/topolayout?style=flat-square&amp;labelColor=10233c&amp;color=bcabff&amp;label=Rust%20MSRV"></a>
  <a href="https://github.com/yaozh16/topolayout/actions/workflows/features.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/yaozh16/topolayout/features.yml?branch=main&amp;style=flat-square&amp;labelColor=10233c&amp;label=CI"></a>
  <a href="https://github.com/yaozh16/topolayout/blob/main/docs/gallery.md"><img alt="Drawn with topolayout" src="https://img.shields.io/badge/drawn%20with-topolayout-53e4c5?style=flat-square&amp;labelColor=10233c"></a>
</p>

<p align="center">
  <strong>topolayout</strong> lays out directed graphs in Rust.<br>
  Get node positions, orthogonal paths and SVGs without external dependencies.<br>
  Enable PNG, JSON or the CLI as needed.
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="#clibinary">CLI</a> ·
  <a href="https://github.com/yaozh16/topolayout/blob/main/docs/guide.md">Guide</a> ·
  <a href="#examples">Examples</a> ·
  <a href="https://github.com/yaozh16/topolayout/blob/main/docs/gallery.md">Gallery</a> ·
  <a href="#benchmarks">Benchmarks</a>
</p>

## Examples

| GPU server | CI/CD pipeline | Worker pools |
|:---:|:---:|:---:|
| [![Two NUMA domains with three GPUs each and a two-way link between NICs][gpu-svg]][gpu-svg] | [![Pipeline with parallel checks and an orange retry path from Canary to Build][pipeline-svg]][pipeline-svg] | [![The same queue with 12 workers on the left and three pools on the right][pools-svg]][pools-svg] |
| Draw the **SVG** with the CLI<br>([JSON input][gpu-json]) or [Rust code][gpu-render].<br>**Layout only** with [Rust code][gpu-layout]. | Draw the **SVG** with the CLI<br>([JSON input][pipeline-json]) or [Rust code][pipeline-render].<br>**Layout only** with [Rust code][pipeline-layout]. | Draw the **SVG** with the CLI<br>([JSON input][pools-json]) or [Rust code][pools-render].<br>**Layout only** with [Rust code][pools-layout]. |

[gpu-svg]: https://raw.githubusercontent.com/yaozh16/topolayout/main/examples/output-svg/23-gpu-server.json.svg
[gpu-render]: https://github.com/yaozh16/topolayout/blob/main/crates/topolayout/examples/gpu_server/draw.rs
[gpu-layout]: https://github.com/yaozh16/topolayout/blob/main/crates/topolayout/examples/gpu_server/main.rs
[gpu-json]: https://github.com/yaozh16/topolayout/blob/main/examples/input-json/23-gpu-server.json

[pipeline-svg]: https://raw.githubusercontent.com/yaozh16/topolayout/main/examples/output-svg/24-pipeline.json.svg
[pipeline-render]: https://github.com/yaozh16/topolayout/blob/main/crates/topolayout/examples/pipeline/draw.rs
[pipeline-layout]: https://github.com/yaozh16/topolayout/blob/main/crates/topolayout/examples/pipeline/main.rs
[pipeline-json]: https://github.com/yaozh16/topolayout/blob/main/examples/input-json/24-pipeline.json

[pools-svg]: https://raw.githubusercontent.com/yaozh16/topolayout/main/examples/output-svg/25-worker-pools.json.svg
[pools-render]: https://github.com/yaozh16/topolayout/blob/main/crates/topolayout/examples/worker_pools/draw.rs
[pools-layout]: https://github.com/yaozh16/topolayout/blob/main/crates/topolayout/examples/worker_pools/main.rs
[pools-json]: https://github.com/yaozh16/topolayout/blob/main/examples/input-json/25-worker-pools.json

## Quick Start

See [Cargo.toml](https://github.com/yaozh16/topolayout/blob/main/crates/topolayout/Cargo.toml) for the minimum Rust version.

<details>
<summary>How the Rust API, CLI and C library fit together</summary>

[![The C API and CLI frontend share the JSON adapter. The adapter and renderer both use the layout engine.](https://raw.githubusercontent.com/yaozh16/topolayout/main/examples/output-svg/28-usage.json.svg)](https://github.com/yaozh16/topolayout/blob/main/examples/input-json/28-usage.json)

</details>

### CLI/binary

#### Install

On x86-64 or ARM64 Linux with glibc, install the prebuilt CLI from GitHub Releases without Rust or Cargo.

```sh
curl --proto '=https' --tlsv1.2 -LsSf \
  https://github.com/yaozh16/topolayout/releases/latest/download/topolayout-installer.sh | sh
```

The installer puts `topolayout` in `$CARGO_HOME/bin` or `~/.cargo/bin`. If your shell cannot find the command, open a new terminal.

You can also build the CLI from source with Cargo.

```sh
cargo install topolayout --features cli
```

#### Usage

##### Print the Layout as JSON (Default)

```sh
echo '{"nodes":[{"id":"API"},{"id":"DB"}],"edges":[{"source":"API","target":"DB"}]}' \
  | topolayout layout

topolayout layout examples/input-json/01-services.json
```

##### Save the Layout as JSON

```sh
topolayout layout examples/input-json/01-services.json -o layout.json
```

##### Export SVG or PNG

```sh
echo '{"nodes":[{"id":"API"},{"id":"DB"}],"edges":[{"source":"API","target":"DB"}]}' \
  | topolayout layout -o api.svg

topolayout layout examples/input-json/01-services.json -o services.png
```

Follow the [JSON walkthrough](https://github.com/yaozh16/topolayout/blob/main/docs/guide.md#arrange-and-style-a-json-diagram) to arrange a worker pool with Grid and Flex, set font sizes and apply styles by class.

##### Read Mermaid C4 or Flowcharts

```sh
topolayout layout examples/input-mermaid/01-containers.mmd -o containers.svg
topolayout layout examples/input-mermaid/02-flowchart.mmd -o flowchart.png
```

The CLI accepts `.mmd` and `.mermaid` files and detects Mermaid on standard input. See the [supported syntax](https://github.com/yaozh16/topolayout/blob/main/docs/guide.md#mermaid) and compatibility limits.

<details>
<summary>More Details</summary>

- [CLI options](https://github.com/yaozh16/topolayout/blob/main/docs/guide.md#command-line)
- [JSON request and response](https://github.com/yaozh16/topolayout/blob/main/docs/interface.md)
- [Sample input](https://github.com/yaozh16/topolayout/blob/main/examples/input-json/01-services.json)

</details>

### Rust

#### Install/Integration

For layout only, run this in your Rust project.

```sh
cargo add topolayout
```

For SVG, enable `render`.

```sh
cargo add topolayout --features render
```

| Output | Cargo feature | Rust API |
|---|---|---|
| Node positions and edge paths | None | `topolayout::Graph` |
| JSON requests and results | `json` | `topolayout::json::compute` |
| SVG | `render` | `topolayout::render::Diagram` |
| SVG and PNG | `png` | `Diagram::save_as` |

#### Usage

##### Generate Layout Only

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

##### Generate Layout and Save as JSON

Enable `features = ["json"]` in `Cargo.toml`.

```rust
use topolayout::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let request = br#"{
        "nodes": [{"id": "API"}, {"id": "DB"}],
        "edges": [{"source": "API", "target": "DB"}]
    }"#;
    std::fs::write("layout.json", json::compute(request)?)?;
    Ok(())
}
```

##### Generate Layout and Save as SVG/PNG

```rust,no_run
use topolayout::render::{Diagram, Icon};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut diagram = Diagram::new();
    diagram.add_node("CPU 0", 132., 48.)?.icon(Icon::Cpu);
    diagram.node("GPU 0")?.icon(Icon::Gpu).fill("#dff7f1");
    diagram.add_edge("CPU 0", "GPU 0")?.stroke("#007e73");
    diagram.save_as("hardware.svg")?;
    Ok(())
}
```

For PNG, use `features = ["png"]` and save to `hardware.png`.

<details>
<summary>More Details</summary>

- [Direction and spacing](https://github.com/yaozh16/topolayout/blob/main/docs/guide.md#rust-sdk)
- [Ports and constraints](https://github.com/yaozh16/topolayout/blob/main/docs/guide.md#constraints-and-grids)
- [Custom layout algorithms](https://github.com/yaozh16/topolayout/blob/main/docs/guide.md#custom-algorithms-and-incremental-layout)
- [Built-in icons](https://github.com/yaozh16/topolayout/blob/main/docs/guide.md#built-in-icons)
- Run the [two-GPU example](https://github.com/yaozh16/topolayout/blob/main/crates/topolayout/examples/styled/draw.rs) with `cargo run --release --features render --example draw_styled`.

</details>

### C-ABI

#### Install/Integration

##### Install the Linux Shared Library

```sh
curl --proto '=https' --tlsv1.2 -LsSf \
  https://github.com/yaozh16/topolayout/releases/latest/download/topolayout-ffi-installer.sh | sh
```

##### Locate the Library

Check the installer's output for `libtopolayout_ffi.so` or search both `~/.cargo/lib` and `~/.cargo/bin`.

```sh
find "${CARGO_HOME:-$HOME/.cargo}" -maxdepth 2 -name libtopolayout_ffi.so
```

If `dlopen` cannot find the library, add its directory to `LD_LIBRARY_PATH` before starting your program. Replace `$HOME/.cargo/lib` with the directory you found.

```sh
export LD_LIBRARY_PATH="$HOME/.cargo/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
```

With cargo-dist's experimental `install-libraries` option, the installer may put the library alongside executables and update `PATH`. Linux uses a separate search path for shared libraries.

#### Usage

##### Load the Library and Compute a Layout

Save this standalone C example as `layout.c`.

```c
#include <dlfcn.h>
#include <stdint.h>
#include <stdio.h>

typedef struct {
    const uint8_t *data;
    size_t len;
} topolayout_buffer;

int main(void) {
    void *lib = dlopen("libtopolayout_ffi.so", RTLD_NOW | RTLD_LOCAL);
    if (!lib) {
        fprintf(stderr, "%s\n", dlerror());
        return 1;
    }

    uint32_t (*version)(void) = dlsym(lib, "topolayout_abi_version");
    uint32_t (*compute)(const uint8_t *, size_t, topolayout_buffer *) =
        dlsym(lib, "topolayout_compute");
    void (*release)(topolayout_buffer *) = dlsym(lib, "topolayout_free");
    if (!version || version() != 1 || !compute || !release) {
        fputs("Expected topolayout C ABI v1\n", stderr);
        dlclose(lib);
        return 1;
    }

    const uint8_t request[] =
        "{\"nodes\":[{\"id\":\"API\"},{\"id\":\"DB\"}],"
        "\"edges\":[{\"source\":\"API\",\"target\":\"DB\"}]}";
    topolayout_buffer out = {0};
    uint32_t status = compute(request, sizeof request - 1, &out);

    FILE *stream = status == 0 ? stdout : stderr;
    if (out.len) fwrite(out.data, 1, out.len, stream);
    fputc('\n', stream);
    release(&out);
    dlclose(lib);
    return status != 0;
}
```

##### Compile and Run

```sh
cc -std=c11 layout.c -ldl -o layout
./layout
```

<details>
<summary>More Details</summary>

- [C API and dynamic loading](https://github.com/yaozh16/topolayout/blob/main/docs/guide.md#c-api-and-dynamic-loading)
- [C header and status codes](https://github.com/yaozh16/topolayout/blob/main/crates/topolayout-ffi/include/topolayout.h)
- [JSON request and response](https://github.com/yaozh16/topolayout/blob/main/docs/interface.md)

</details>

## Benchmarks

### Layout Quality

Totals across the 17 graphs supported by all three engines, with edge bundling off.

<!-- BEGIN benchmark: quality -->

| Metric | topolayout | Pele | Shoal |
|---|---:|---:|---:|
| Overlapping node pairs | 0 | 0 | 0 |
| Edges through unrelated nodes | 0 | 0 | 0 |
| Edge crossings | 18 | 895 | 2,849 |
| Crossings marked by line jumps | 18 | 0 | 0 |
| Overlapping edge length | 0 | 81,106 | 600,428 |
| Bends | 390 | 438 | 658 |
| Total edge length | 277,062 | 397,415 | 720,074 |
| Layout area | 7,550,112 | 9,059,669 | 21,154,288 |

<!-- END benchmark: quality -->

| topolayout | Pele | Shoal |
|:---:|:---:|:---:|
| [![Nine nodes and 18 edges with line jumps at every crossing][topolayout-crossings]][topolayout-crossings] | [![The same graph routed by Pele][pele-crossings]][pele-crossings] | [![The same graph routed by Shoal][shoal-crossings]][shoal-crossings] |

[topolayout-crossings]: https://raw.githubusercontent.com/yaozh16/topolayout/main/examples/output-svg/15-crossings.json.svg
[pele-crossings]: https://raw.githubusercontent.com/yaozh16/topolayout/main/docs/assets/pele-crossings.svg
[shoal-crossings]: https://raw.githubusercontent.com/yaozh16/topolayout/main/docs/assets/shoal-crossings.svg

### Performance

Median layout time with edge bundling off.

<!-- BEGIN benchmark: performance -->

| Graph | Nodes | Edges | topolayout (ms) | Pele (ms) | Shoal (ms) |
|---|---:|---:|---:|---:|---:|
| Binary tree | 100 | 99 | 0.105 | 0.270 | 0.332 |
| Binary tree | 1,000 | 999 | 1.821 | 3.375 | 4.675 |
| Branching DAG | 100 | 196 | 1.429 | 1.871 | 3.286 |
| Branching DAG | 1,000 | 1,996 | 181.425 | 43.902 | 241.227 |
| Cyclic graph | 100 | 118 | 0.189 | 0.491 | 0.520 |
| Cyclic graph | 1,000 | 1,198 | 2.694 | 9.274 | 8.419 |

<!-- END benchmark: performance -->

[Full results and reproduction steps](https://github.com/yaozh16/topolayout/blob/main/docs/benchmarks.md)

## Development

- [Compatibility](https://github.com/yaozh16/topolayout/blob/main/docs/compatibility.md)
- [Code layout](https://github.com/yaozh16/topolayout/blob/main/docs/architecture/code-layout.md)
- [Tests](https://github.com/yaozh16/topolayout/blob/main/docs/guide.md#development-and-benchmarks)
- [Algorithms](https://github.com/yaozh16/topolayout/blob/main/docs/architecture/algorithms.md)
- [Doc layout](https://github.com/yaozh16/topolayout/blob/main/docs/architecture/doc-layout.md)

## Licensing

[MIT](https://github.com/yaozh16/topolayout/blob/main/LICENSE-MIT) or [Apache-2.0](https://github.com/yaozh16/topolayout/blob/main/LICENSE-APACHE)
