# Topolayout versions and compatibility

Public versioning starts at `0.1.0`. The Rust SDK, SVG renderer, JSON adapter, CLI and C library share the same Cargo version. Earlier development numbers identify internal iterations.

## Rust SDK

`topolayout` uses only the standard library and requires Rust 1.90 or later. The crate root exports the public graph, geometry, configuration, layout and extension APIs. Include a wildcard arm when matching non-exhaustive enums. Handle errors by `LayoutError` variant. Display strings can change.

Node, group and edge IDs are zero-based insertion indices within their own graph and collection. The same implementation produces reproducible results for the same ordered input and configuration. Upgrades can change ordering, port positions and paths. Allow for floating-point error when checking geometry. Test topology, bounds and geometric constraints. Save the layout result if you need to reproduce a specific drawing.

Custom layout algorithms receive indices local to the current container. They place rectangles using finite, nonnegative coordinates and must avoid overlaps. The built-in grid fills rows in order. The layered layout follows the configured direction. `LayoutSession` retains one generation of component results for ordinary layered layouts. The application owns the graph and its rendering data.

## Routing and views

Orthogonal layered layouts enable automatic bundling by default. Each edge retains its complete path. Use `Bundling::Off` or `"bundling":"off"` in JSON to allocate channels independently. Shared segments can change bend locations and canvas dimensions. To restore automatic routing for an edge with explicit ports, pass two `None` values to `set_ports`.

Orthogonal routes use arc jumps by default. JSON responses include the `jumps` array unless `options.line_jump` is `"none"`. When constructing a Rust `LayoutResult` manually, supply `jumps` or use `..Default::default()` for an empty list.

`Graph::layout_view` reads the original graph and computes geometry for the requested view. Aggregation, collapse and set markers can change visible array indices and lengths. Use `origins` to connect the result to the original data. Each view is independent of the previous layout. Coordinates can change between views. Omitting `view` preserves the original JSON response structure.

## JSON and native interfaces

The [JSON v1](interface.md) `version` and the C ABI major version are independent of the Cargo version. Older implementations reject unknown request fields from newer clients. Clients should tolerate additional response fields and associate data by original names and indices. Use UTF-8.

For clients that send requests to older builds, supply `width` and `height` on every node and omit `node_defaults`. Current builds also accept these explicit dimensions.

In the Linux bundle, `bin/topolayout` runs the CLI, `include/topolayout.h` defines ABI v1, and `lib` contains the static archive and shared library. Within one ABI version, function signatures, buffer layout, release rules and status code meanings stay the same. After loading the shared library, call `topolayout_abi_version` first and check that it returns 1.

```sh
bin/topolayout layout examples/input-json/17-numa.json
cc -Iinclude examples/consumer.c lib/libtopolayout_ffi.a -ldl -lpthread -lm -o consumer
./consumer < examples/input-json/17-numa.json
cc -Iinclude -DDYNAMIC examples/consumer.c -ldl -o dynamic
TOPOLAYOUT_LIB="$PWD/lib/libtopolayout_ffi.so" ./dynamic < examples/input-json/17-numa.json
```

For static linking, use the archive for your platform. Before calling `dlclose`, release all results through the library that allocated them, wait for concurrent calls to finish and discard function pointers. The system loader determines when to unmap the library.
