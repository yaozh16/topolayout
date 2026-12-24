# Validation decisions

`[√]` Approved · `[x]` Rejected · `[?]` Existing, pending review · `[ ]` Proposed

## Graph and geometry

- [√] Check node dimensions, unique names and edge endpoints.
- [√] Check spacing, coordinates, paths and the per-component limit on dummy nodes.
- [√] Require a group tree, consistent position constraints and ports within node bounds.
- [√] Check crossings, reciprocal routes, path completeness, disconnected components and bundling in all four directions.
- [√] Check overlapping memberships, shared resource placement, group obstacles and independent routes.
- [√] Check aggregation, collapse, expansion, edge classes and ports. Preserve every original node and edge ID.
- [√] Check cache reuse, invalidation and agreement with a full layout.

## Interfaces and measurements

- [√] Check JSON, CLI and C ABI agreement, buffer release and dynamic loading.
- [√] Verify the packaged SDK dependencies, header and native clients. Compare CLI and library output for each example.
- [√] Compare performance with identical inputs, resource limits and complete samples.
- [√] Compare matching bundling modes. Measure crossings, shared length and other overlap separately.
