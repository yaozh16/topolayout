# Topolayout versions and compatibility

Version 0.2.0 combines the Rust SDK, renderer, JSON adapter and CLI in the `topolayout` package. The separate `topolayout-ffi` package uses the same version and enables only `json`. JSON v1 and C ABI v1 remain unchanged.

## Rust SDK

When upgrading from 0.1, keep existing imports such as `topolayout::Graph`. For applications that used the workspace packages, replace `topolayout_render` with `topolayout::render` and `topolayout_json` with `topolayout::json`. Enable the corresponding `render` and `json` features. Version 0.2 removes the deprecated `save_svg` method. Use `save_as("diagram.svg")`. Enable `png` to save PNG files. Install the [prebuilt Linux CLI](https://github.com/yaozh16/topolayout#clibinary) or run `cargo install topolayout --features cli`.

The default SDK and SVG renderer use only the standard library and require Rust 1.90 or later. The crate root exports the public graph, geometry, configuration, layout and extension APIs. Include a wildcard arm when matching non-exhaustive enums. Handle errors by `LayoutError` variant. Display strings can change.

Node, group and edge IDs are zero-based insertion indices within their own graph and collection. The same implementation produces reproducible results for the same ordered input and configuration. Upgrades can change ordering, port positions and paths. Allow for floating-point error when checking geometry. Test topology, bounds and geometric constraints. Save the layout result if you need to reproduce a specific drawing.

Custom layout algorithms receive indices local to the current container. They place rectangles using finite, nonnegative coordinates and must avoid overlaps. The built-in grid fills rows in order. The layered layout follows the configured direction. `LayoutSession` retains one generation of component results for ordinary layered layouts. The application owns the graph and its rendering data.

## Routing and views

Orthogonal layered layouts enable automatic bundling by default. Each edge retains its complete path. Use `Bundling::Off` or `"bundling":"off"` in JSON to allocate channels independently. Shared segments can change bend locations and canvas dimensions. To restore automatic routing for an edge with explicit ports, pass two `None` values to `set_ports`.

Orthogonal routes use arc jumps by default. JSON responses include the `jumps` array unless `options.line_jump` is `"none"`. When constructing a Rust `LayoutResult` manually, supply `jumps` or use `..Default::default()` for an empty list.

`Graph::layout_view` reads the original graph and computes geometry for the requested view. Aggregation, collapse and set markers can change visible array indices and lengths. Use `origins` to connect the result to the original data. Each view is independent of the previous layout. Coordinates can change between views. Omitting `view` preserves the original JSON response structure.

## JSON and native interfaces

The [JSON v1](interface.md) `version` and the C ABI major version are independent of the Cargo version. Older implementations reject unknown request fields from newer clients. Clients should tolerate additional response fields and associate data by original names and indices. Use UTF-8.

For clients that send requests to older builds, supply `width` and `height` on every node and omit `node_defaults`. Current builds also accept these explicit dimensions.

JSON requests now default node dimensions to `"auto"`, including aggregate and collapsed titles. Existing requests that omit sizes can produce different bounds and routes. To retain the previous ordinary-node dimensions, set `"node_defaults":{"width":96,"height":40}`. Replacement nodes have independent defaults, so set their dimensions explicitly when preserving an earlier layout. The low-level Rust `Graph::add_default_node` and `ViewSpec::collapse_group` APIs keep their fixed-size contracts.

In 0.2.2, icons and visible member grids contribute to automatic dimensions. To preserve a particular rectangle, set both `width` and `height` on that node, aggregate or collapsed group. To keep a specific connection point, set `from_port` or `to_port` on that edge. The other end can stay automatic.

The JSON and Rust settings `member_spacing` and `member_rank_spacing` still work in 0.2.2 and are planned for deprecation in 0.3.0. In `style[].render`, replace `"member_spacing":8` with `"member_grid":{"column_gaps":8}`. Use `row_gaps` for `member_rank_spacing`. For Rust, see the [member grid settings](interface.md#rendering-defaults).

The `topolayout-ffi` release archives contain `libtopolayout_ffi.so` and `topolayout.h`. The FFI installer puts the library in `$CARGO_HOME/lib` or `~/.cargo/lib`. Set `TOPOLAYOUT_FFI_NO_MODIFY_PATH=1` when running the installer to leave your shell's `PATH` unchanged.

Within one ABI version, function signatures, buffer layout, release rules and status code meanings stay the same. After loading the shared library, call `topolayout_abi_version` first and check that it returns 1.

The following commands use the separate Linux bundle built by `scripts/release.sh`, which also includes the CLI, static archive and examples.

```sh
bin/topolayout layout examples/input-json/17-numa.json
cc -Iinclude examples/consumer.c lib/libtopolayout_ffi.a -ldl -lpthread -lm -o consumer
./consumer < examples/input-json/17-numa.json
cc -Iinclude -DDYNAMIC examples/consumer.c -ldl -o dynamic
TOPOLAYOUT_LIB="$PWD/lib/libtopolayout_ffi.so" ./dynamic < examples/input-json/17-numa.json
```

For static linking, use the archive for your platform. Before calling `dlclose`, release all results through the library that allocated them, wait for concurrent calls to finish and discard function pointers. The system loader determines when to unmap the library.
