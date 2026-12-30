# Changelog

## v0.2.2

Try the [job queue walkthrough](https://github.com/yaozh16/topolayout/blob/v0.2.2/docs/guide.md#arrange-and-style-a-json-diagram) to arrange, style and render a complete JSON diagram.

- Nest [`grid`, `flex_LR` and `flex_TB`](https://github.com/yaozh16/topolayout/blob/v0.2.2/docs/interface.md#sibling-arrangements) in JSON or use `Graph::arrange` and `Diagram::arrange` in Rust. A `spacer` leaves room for edges to pass through. Pinning a member moves the whole block.
- Set [`font_size`](https://github.com/yaozh16/topolayout/blob/v0.2.2/docs/interface.md#text-layout) once for the diagram. Override it independently for group titles, aggregate and collapsed titles, members, nodes and edge labels.
- Style nodes, groups and edges [by class](https://github.com/yaozh16/topolayout/blob/v0.2.2/docs/interface.md#image-styles). Class, ID and index rules apply in order, so a later rule can replace one property and keep the rest.
- **Automatic sizing can change existing drawings.** The CLI, Rust JSON adapter and C API now include icons and visible member grids in layout. With a fixed width and automatic height, labels wrap and the container grows to fit the rows.
- Orthogonal routes can connect uneven nodes with a straight line when their facing sides overlap. Automatic ports account for intervening obstacles and return paths. Explicit ports keep their offsets.
- `member_spacing` and `member_rank_spacing` still work. Both are planned for deprecation in 0.3.0. Use [`member_grid.column_gaps` and `member_grid.row_gaps`](https://github.com/yaozh16/topolayout/blob/v0.2.2/docs/interface.md#rendering-defaults) for uniform or individual gaps in JSON and Rust.

## v0.2.1

- The CLI now reads [Mermaid flowcharts and C4 diagrams](https://github.com/yaozh16/topolayout/blob/v0.2.1/docs/guide.md#mermaid) from `.mmd` files, `.mermaid` files or standard input. Try `topolayout layout diagram.mmd -o diagram.svg`.
- **JSON nodes now fit their text by default.** This can change node positions and edge routes. To keep the previous 96 × 40 size for ordinary nodes, set `"node_defaults":{"width":96,"height":40}`. Set dimensions separately on aggregates and collapsed groups.
- Aggregates and collapsed groups support automatic sizing and independent `text_layout` settings. Aggregates also accept a display title in `text`. With automatic height, `show_members` reserves space below the title for the member grid.
- The Rust renderer adds `Style::shape` for circles, diamonds, cylinders and other node shapes. Edges meet the shape outline. Use `Style::arrows` to draw arrowheads at both ends, at the target only or at neither end.
- `bash benchmarks/run.sh` now reports progress and updates the saved measurements and documentation tables. Pass `--no-update` to keep the results in the output directory only.

## v0.2.0

- Combined the Rust SDK, renderer, JSON adapter and CLI in the `topolayout` crate. The default SDK and SVG renderer have no third-party dependencies.
- Moved `topolayout_render` to `topolayout::render` and `topolayout_json` to `topolayout::json`. Enable the corresponding `render` or `json` feature.
- Removed `save_svg`. Use `save_as("diagram.svg")` for SVG output. Enable the `png` feature to save PNG files.
- Added separate CLI and C library installers for x86-64 and ARM64 Linux. To build the CLI from source, run `cargo install topolayout --features cli`. The C library remains in `topolayout-ffi` and retains C ABI v1.

## v0.1.1

- Added automatic text sizing and wrapping for nodes and edge labels. JSON requests can set shared node dimensions and text settings in `node_defaults`.
- Added `save_as` to select SVG or PNG output by file extension. Deprecated `save_svg`.
- The CLI now uses the same layout and output logic for JSON and C4-PlantUML input.
- Improved routing at nested group boundaries and preserved connections when groups collapse. Automatic port ordering reduces edge crossings.

## v0.1.0

- Released the Rust SDK for layered graph layout and orthogonal edge routing, with support for nested groups, aggregation and collapsed views.
- Added SVG rendering in Rust, a CLI for JSON and C4-PlantUML input, and a C API for JSON layout requests.
