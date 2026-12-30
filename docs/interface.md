# JSON v1 interface

The CLI and C API use the same UTF-8 JSON [request](#request) and [response](#response).
In a field path, `$` is the document root and `[]` stands for any array index. The first edge's label text is at `$.edges[0].label.text`.
In a type, `[]` means an array. All indices start at zero. Each `enum` lists all possible string values. Use the exact spelling and case shown.

## Request

Field names are case-sensitive. Unknown fields cause an error. Required fields apply only when their parent object is present.
Omit a field to use its default. Optional fields also accept `null` unless the default is `[]` or `{}`.

| JSON field path | Type | Required | Default | Allowed values and behavior |
|---|---|---|---|---|
| `$.version` | integer | No | `1` | Only `1` is supported. |
| `$.style` | object[] | No | Omitted | [Image styles](#image-styles). Icon and member layout settings also affect automatic dimensions. |
| `$.font_size` | number | No | By role | Default font size for nodes, group and proxy titles, members and edge labels. |
| `$.proxy_defaults.text_layout` | object | No | `{}` | Shared text settings for aggregate and collapsed group titles. |
| `$.member_defaults.text_layout` | object | No | `{}` | Text settings for original nodes shown inside a proxy. |
| `$.edge_label_defaults.text_layout` | object | No | `{}` | Shared text settings for edge captions. |
| `$.node_defaults` | object | No | `{}` | Shared dimensions and text settings for `nodes`. Aggregates and collapsed groups keep their own defaults. |
| `$.node_defaults.width` | number or `"auto"` | No | `"auto"` | Positive width including padding, or [automatic sizing](#text-layout). |
| `$.node_defaults.height` | number or `"auto"` | No | `"auto"` | Positive height including padding, or [automatic sizing](#text-layout). |
| `$.node_defaults.text_layout` | object | No | `{}` | Shared [text settings](#text-layout) for original nodes. |
| `$.nodes` | object[] | Yes | — | Nodes to place. An empty array is valid. |
| `$.nodes[].id` | string | Yes | — | Node ID. Must be unique across nodes and groups. |
| `$.nodes[].class` | string | No | Omitted | Class for [node styles](#image-styles), including nodes shown inside member grids. |
| `$.nodes[].text` | string | No | `id` | Display text. Nodes can share text. Edges and constraints use IDs. |
| `$.nodes[].width` | number or `"auto"` | No | `node_defaults.width` | Positive width including padding, or [automatic sizing](#text-layout). |
| `$.nodes[].height` | number or `"auto"` | No | `node_defaults.height` | Positive height including padding, or [automatic sizing](#text-layout). |
| `$.nodes[].text_layout` | object | No | `{}` | Overrides each supplied [text setting](#text-layout) in `node_defaults`. |
| `$.nodes[].parent` | string | No | Root | ID of the containing group. |
| `$.group_defaults.text_layout` | object | No | `{}` | Shared [text settings](#text-layout) for group titles. |
| `$.groups` | object[] | No | `[]` | Containers for nodes and groups. Children can appear before their parents. |
| `$.groups[].id` | string | Yes | — | Group ID. Must be unique across nodes and groups. |
| `$.groups[].class` | string | No | Omitted | Class for group styles when expanded and node styles when collapsed. |
| `$.groups[].text` | string | No | `id` | Group title. A collapsed group keeps this text on its replacement node. |
| `$.groups[].text_layout` | object | No | `{}` | Overrides individual fields in `group_defaults.text_layout`. |
| `$.groups[].parent` | string | No | Root | ID of the enclosing group. Parent links must be acyclic. |
| `$.edges` | object[] | No | `[]` | Directed connections between nodes. |
| `$.edges[].source` | string | Yes | — | Node ID at the start of the edge. |
| `$.edges[].target` | string | Yes | — | Node ID at the end of the edge. |
| `$.edges[].from_port` | object | No | Automatic | Port on the source node. |
| `$.edges[].from_port.side` | enum | Yes | — | Use `"left"`, `"right"`, `"top"` or `"bottom"` on the source node. |
| `$.edges[].from_port.offset` | number | Yes | — | From `0` (left or top) to `1` (right or bottom). Use `0.5` for the midpoint. |
| `$.edges[].to_port` | object | No | Automatic | Port on the target node. |
| `$.edges[].to_port.side` | enum | Yes | — | Use `"left"`, `"right"`, `"top"` or `"bottom"` on the target node. |
| `$.edges[].to_port.offset` | number | Yes | — | From `0` (left or top) to `1` (right or bottom). Use `0.5` for the midpoint. |
| `$.edges[].class` | string | No | Omitted | Class for [edge styles](#image-styles). Only edges with matching classes can merge during [aggregation or group collapse](#aggregation-and-collapse). |
| `$.edges[].label` | object | No | No label | Use `{"text": ["POST", "/jobs"]}` for a [two-line label](#aggregation-and-collapse). |
| `$.edges[].label.text` | string or string[] | Yes | — | Lines in display order. A `\n` starts a new line. An empty array removes the label. |
| `$.edges[].label.width` | number or `"auto"` | No | Measured | Positive width including padding, or [automatic sizing](#text-layout). |
| `$.edges[].label.height` | number or `"auto"` | No | Measured | Positive height including padding, or [automatic sizing](#text-layout). |
| `$.edges[].label.text_layout` | object | No | `{}` | [Text settings](#text-layout) for this caption. |
| `$.constraints` | object[] | No | `[]` | Position, alignment, order, group size and [sibling arrangements](#sibling-arrangements). |
| `$.constraints[].type` | enum | Yes | — | `"pin"` fixes the top left of an item at `(x, y)`.<br>`"align"` aligns centers on one axis.<br>`"order"` places items in the listed order.<br>`"equal_size"` gives sibling groups the largest measured width and height in the set.<br>`"grid"`, `"flex_LR"` and `"flex_TB"` arrange siblings. |
| `$.constraints[].id` | string | For `"pin"` | — | Node or group ID. |
| `$.constraints[].x` | number | For `"pin"` | — | Left edge relative to the parent's content area, at least `0`. |
| `$.constraints[].y` | number | For `"pin"` | — | Top edge relative to the parent's content area, at least `0`. |
| `$.constraints[].axis` | enum | For `"align"` or `"order"` | — | `"x"` aligns centers in a column or orders items left to right.<br>`"y"` aligns centers in a row or orders items top to bottom. |
| `$.constraints[].items` | string[] | For `"align"`, `"order"` or `"equal_size"` | — | Sibling IDs. `"equal_size"` takes only group IDs and skips collapsed groups. |
| `$.options` | object | No | `{}` | Layout and routing settings. Omitted settings inherit the Rust SDK defaults. Distances are positive and finite unless noted. |
| `$.options.direction` | enum | No | `"TB"` | `"TB"` top to bottom<br>`"BT"` bottom to top<br>`"LR"` left to right<br>`"RL"` right to left |
| `$.options.columns` | integer | No | Layered layout | A positive column count selects a grid. Nodes fill each row in input order. |
| `$.options.routing` | enum | No | `"orthogonal"` | `"orthogonal"` uses horizontal and vertical segments.<br>`"straight"` connects distinct nodes directly and disables crossing marks. |
| `$.options.bundling` | enum | No | `"auto"` | `"auto"` lets orthogonal routes share segments.<br>`"off"` routes each edge independently. Paths can still overlap. |
| `$.options.line_jump` | enum | No | `"arc"` | `"arc"` requests a semicircle at a [crossing](#arcs-and-gaps-at-crossings).<br>`"gap"` leaves a break in the line.<br>`"none"` skips detection and omits `$.jumps`. |
| `$.options.jump_radius` | number | No | `5` | Requested arc radius or half the gap width. |
| `$.options.node_spacing` | number | No | `60` | Spacing between nodes in a layer. |
| `$.options.rank_spacing` | number | No | `72` | Spacing between layers. |
| `$.options.edge_spacing` | number | No | `16` | Spacing between routes. |
| `$.options.port_spacing` | number | No | `16` | Spacing between ports on a node. |
| `$.options.edge_label_gap` | number | No | `1` | Preferred distance from the label box to its own line segment. |
| `$.options.edge_label_clearance` | number | No | `3` | Clearance from other segments, nodes and labels. |
| `$.options.edge_label_end_gap` | number | No | `12` | Space reserved at each end of a labeled span. |
| `$.options.arrow_size` | number | No | `8` | Arrow width and length. Caption placement reserves the same distance at the end of each path. |
| `$.options.corner_radius` | number | No | `8` | Preferred radius of a right-angle bend. Use zero for square corners. |
| `$.options.edge_label_anchor_radius` | number | No | `7` | Prefer label anchors at least this far from other paths. Zero disables the preference. |
| `$.options.group_lane_padding` | number | No | `0.5` | Extra padding for each turning lane as a multiple of `edge_spacing`. Zero keeps the base padding. |
| `$.options.group_lane_limit` | integer | No | `8` | Maximum number of turning lanes that contribute to group padding. |
| `$.view` | object | No | Omitted | Logical sets, [aggregation and collapse](#aggregation-and-collapse). Even `{}` enables [index mappings](#original-id-lookup). |
| `$.view.memberships` | object[] | No | `[]` | Logical sets that can overlap without changing group membership. |
| `$.view.memberships[].id` | string | Yes | — | Unique set ID used in [regions](#regions-and-bundles). |
| `$.view.memberships[].members` | string[] | Yes | — | Node IDs in the set. A node can belong to several sets. |
| `$.view.shared` | object[] | No | `[]` | [Shared resources](../examples/input-json/18-memberships.json) to place near their users. |
| `$.view.shared[].id` | string | Yes | — | ID of an existing resource node. |
| `$.view.shared[].members` | string[] | Yes | — | User node IDs. The resource moves to their deepest common group or to the root. |
| `$.view.aggregates` | object[] | No | `[]` | [Combine sibling nodes](#aggregation-and-collapse) into one node. |
| `$.view.aggregates[].id` | string | Yes | — | New ID unique across nodes, groups and aggregates. |
| `$.view.aggregates[].class` | string | No | Omitted | Class for styling the aggregate as a node. Members retain their own classes. |
| `$.view.aggregates[].members` | string[] | Yes | — | Nonempty list of sibling node IDs. Each node can join at most one aggregate. |
| `$.view.aggregates[].text` | string | No | `id` | Display title of the replacement node. |
| `$.view.aggregates[].width` | number or `"auto"` | No | `"auto"` | Width including padding, measured from the title by default. |
| `$.view.aggregates[].height` | number or `"auto"` | No | `"auto"` | Height including padding, measured from the title by default. |
| `$.view.aggregates[].text_layout` | object | No | `{}` | Independent node [text settings](#text-layout) for the title. |
| `$.view.aggregates[].show_members` | boolean | No | `false` | Display the original nodes inside this aggregate in SVG and PNG. |
| `$.view.collapsed_groups` | array | No | `[]` | [Collapse a group](#aggregation-and-collapse) into one node. Position constraints still apply. Constraints on hidden members are inactive. |
| `$.view.collapsed_groups[]` | string or object | — | — | Use a group ID or an object such as `{"id": "worker", "height": 48}`. |
| `$.view.collapsed_groups[].id` | string | Object form | — | Existing group ID. |
| `$.view.collapsed_groups[].width` | number or `"auto"` | No | `"auto"` | Width including padding, measured from the group display text by default. |
| `$.view.collapsed_groups[].height` | number or `"auto"` | No | `"auto"` | Height including padding, measured from the group display text by default. |
| `$.view.collapsed_groups[].text_layout` | object | No | `{}` | Independent node [text settings](#text-layout) for the collapsed title. |
| `$.view.collapsed_groups[].show_members` | boolean | No | `false` | Display descendant nodes inside this collapsed group in SVG and PNG. Use the object form to enable it. |

### Sibling arrangements

Use `grid` to share column widths across rows and row heights across columns. Nest `flex_LR` for a horizontal sequence or `flex_TB` for a vertical one. Here E and G stack in the middle cell. Increasing G's height moves the last row down and keeps D and F vertically centered.

```json
{
  "constraints": [{
    "type": "grid",
    "column_gaps": [20, 32],
    "row_gaps": 16,
    "rows": [
      ["A", "B", "C"],
      ["D", {"type": "flex_TB", "gap": 8, "members": ["E", "G"]}, "F"],
      [{"id": "H", "stretch_x": true}, "I", {"id": "J", "align_x": "end"}]
    ]
  }]
}
```

Each entry in `rows` or `members` accepts an ID, an object with `id`, a spacer or another arrangement. Items and nested arrangements can set `align_x` and `align_y` to `start`, `center` (default) or `end`. Set `stretch_x` or `stretch_y` to `true` to fill the cell on that axis. Stretching the frame preserves the font size.

Use `{"type":"spacer"}` to leave a grid cell empty. Its row and column still line up with the other cells. Optional `width` and `height` each default to zero. A spacer has no ID or output node, and edges can pass through it.

```json
{"type":"flex_LR","gap":10,"members":["A",{"type":"spacer","width":40},"B"]}
```

This leaves 60 units between A and B, including a gap on each side of the spacer. In Rust the same slot is `Member::Spacer { width: 40.0, height: 0.0 }`.

Flex takes a single `gap`. Grid accepts one number per axis or an array of consecutive gaps. Horizontal and vertical gaps default to `node_spacing` and `rank_spacing`. Adjacent cells leave extra room for direct edge labels when needed. Directions follow the canvas axes.

Use one parent for all items in a block. The block moves as a unit when a member is pinned, aligned or ordered. Only the original nodes and groups appear in the output. Collapsed groups retain their cell. Hidden items leave a hole in a grid and drop out of a flex sequence.

Orthogonal routes can use a common coordinate on opposing faces. The router looks for open intervals between obstacles and separates return paths where space permits. A specified port stays at its requested offset.

### Text layout

Set each axis independently. The layout engine measures the display text before it places nodes or routes edges. The renderer fits the same lines inside the final rectangle. A line break in the input always starts a new line.

| Width | Height | Result |
|---|---|---|
| `"auto"` | `"auto"` | Use the widest line and the full line stack, plus padding. |
| Number | `"auto"` | Wrap to the available width and increase the height to fit all lines. |
| `"auto"` | Number | Use the widest line plus padding. Shrink the text if the lines exceed the height. |
| Number | Number | Keep both dimensions and all explicit breaks. Shrink the text to fit. |

Omitted node dimensions inherit `node_defaults`, which defaults to automatic width and height. The default font size stays at 15 while the node expands to fit its text. A numeric width with automatic height wraps the text. Aggregates and collapsed groups use the same sizing modes with independent defaults and title settings. An edge label with only a numeric width keeps its original line count. Set its height to `"auto"` to enable wrapping. The engine prefers word boundaries, can split long words and allows breaks between CJK characters.

Text dimensions and padding use layout units. Each local field takes precedence over the corresponding role default. Members inherit remaining text settings from `node_defaults.text_layout` and measure their own rectangles. For font size, the next fallback is the root `font_size`, then the built-in value below. An implicit line height keeps the role's default leading. A group reserves space above its contents for every title line.

For example, `{"font_size":17,"member_defaults":{"text_layout":{"font_size":14}}}` uses 17 for titles, nodes and edge labels and 14 inside member grids. Aggregate titles, collapsed group titles and displayed members use the built-in values in the Node column.

| Field | Group title | Node | Edge label | Meaning |
|---|---|---|---|---|
| `font_size` | 18 | 15 | 14 | Positive font size for width estimates and the maximum size for rendering. |
| `line_height` | 22 | 20 | 19 | Positive height reserved for each line, including blank lines. |
| `padding_x` | 8 | 12 | 2 | Nonnegative space on each horizontal side. |
| `padding_y` | 1 | 8 | 1 | Nonnegative space above and below the text. |
| `baseline_em` | 0.34 | 0.34 | 0.34 | Offset below the center of each line in multiples of the rendered font size. |

```json
{
  "node_defaults": {"width": 120, "height": "auto", "text_layout": {"padding_x": 8}},
  "nodes": [{"id": "a", "text": "Read input files"}, {"id": "b", "width": "auto"}],
  "edges": [{"source": "a", "target": "b",
             "label": {"text": "Send the result", "width": 72, "height": "auto"}}]
}
```

### Image styles

Rules apply in array order. Each rule overrides only the properties it supplies. The CLI, Rust JSON adapter and C API account for icon placement, `icon_size`, `icon_gap` and member grids before positioning nodes. Horizontal icons reserve space before text wraps. Vertical icons add height above or below the lines. Padding surrounds the whole combination. Colors, strokes and font weights affect only image export.

```json
{
  "groups": [{"id": "rack", "class": "hardware"}],
  "nodes": [
    {"id": "CPU 0", "class": "processor", "parent": "rack"},
    {"id": "CPU 1", "class": "processor", "parent": "rack"}
  ],
  "edges": [{"source": "CPU 0", "target": "CPU 1", "class": "data"}],
  "style": [
    {"background": "#f4f7fc"},
    {"groups": {"class": "hardware"}, "stroke": "#3866b1"},
    {"nodes": {"class": "processor"}, "icon": "cpu", "icon_position": "right", "stroke": "#007e73"},
    {"edges": {"class": "data"}, "stroke": "#8641AA", "dashed": true},
    {"nodes": ["CPU 0"], "fill": "#e9faf6"}
  ]
}
```

| Rule field | Meaning |
|---|---|
| `render` | Shared [rendering defaults](#rendering-defaults) for the image. No selector is required. |
| `background` | Solid color for the whole image, including gaps around line jumps. No selector is required. |
| `nodes`, `groups` | An array of IDs or `{"class":"name"}`. Use `groups` for expanded frames and `nodes` for ordinary nodes, collapsed groups, aggregates and displayed members. |
| `edges` | An array of zero-based input edge indices or `{"class":"name"}`. A merged path receives styles from its original edges in rule order. Hidden edges have no effect. |
| `icon` | Built-in node icon name, such as `cpu` or `gpu`. Run `topolayout icons` for all names and paths. |
| `icon_position` | Position relative to the node label. Use `left` (default), `right`, `top` or `bottom`. The icon and label share the node rectangle. |
| `fill`, `color` | Background and text color of a node, group or edge caption, respectively. |
| `stroke`, `stroke_width` | Outline or route color and nonnegative line width. Icons and arrowheads use the stroke color. |
| `dashed` | Set to `true` for a dashed edge with a solid arrowhead. Set the dash and gap lengths in `style[].render.edge_dash`. |

Class names match exactly within the selected element type. Unmatched selectors have no effect. Class and ID selectors have equal priority. In the example both processors get the same icon and stroke, then the final rule sets the fill of CPU 0 alone.

Use `#RGB` or `#RRGGBB` colors. Unsupported colors and widths fall back to the defaults. See the [two-GPU example](../examples/input-json/26-styled.json) for a rule that colors a node and its incoming edge together.

### Rendering defaults

Set `style[].render` to change the image defaults. Each object overrides only the fields it supplies. Individual selectors can still set colors and line widths. In Rust, use `Diagram::render_config()` or `Styles::render`. The [RenderConfig definition](../crates/topolayout/src/render/style/config.rs) lists the default values.

```json
{"style": [{"render": {"margin": 12, "node_radius": 4, "edge_width": 2}}]}
```

| Area | Fields |
|---|---|
| Canvas | `margin` on each side, `min_width`, `min_height`, `font_family`, `palette` (four colors) |
| Nodes | `node_color`, `node_background`, `node_radius`, `node_stroke_width`, `node_fill_opacity`, `node_font_weight` |
| Groups | `group_radius`, `group_stroke_width`, `group_stroke_opacity`, `group_fill_opacity`, `group_font_weight` |
| Paths | `edge_color`, `edge_width`, `edge_dash`, `jump_halo` (extra width on each side) |
| Captions | `edge_label_color`, `edge_label_radius`, `edge_label_font_weight`, `leader_color`, `leader_dash`, `leader_radius` |
| Icons | `icon_size`, `icon_gap`, `icon_stroke_width`, `icon_cross_ratio`, `icon_width_ratio`, `icon_height_ratio` |
| Member grids | `member_grid.column_gaps`, `member_grid.row_gaps`, `member_header_ratio`, `member_header_max`, `member_width_ratio`, `member_height_ratio` |
| Membership regions | `region_radius`, `region_fill_opacity`, `region_dash` |

Each dash pattern is a pair of lengths `[dash, gap]`. Use numeric font weights and fractions for opacity and ratios.

Set `"member_grid":{"column_gaps":8,"row_gaps":6}` inside `style[].render` for uniform spacing. Arrays specify individual gaps. The defaults are 4 horizontally and 6 vertically. Each axis can be updated independently. In Rust use `config.member_grid.column_gaps = Some(Gaps::Uniform(8.0))` with `topolayout::Gaps`.

The older `member_spacing` and `member_rank_spacing` parameters in JSON and Rust are planned for deprecation in 0.3.0. They feed the same grid as `member_grid.column_gaps` and `member_grid.row_gaps`, respectively.

### Aggregation and collapse

Both sides use the same display text with different IDs. Only the right side appears in `view`.

```json
{
  "view": {
    "aggregates": [{"id": "pair", "members": ["right_a", "right_b"], "width": 112}],
    "collapsed_groups": ["right_worker"]
  }
}
```

Aggregate titles also accept automatic sizing and their own text settings. For example, use `{"id":"pool","text":"Background workers","members":["a","b"],"width":140,"height":"auto"}` to wrap the title while keeping the default font size.

![The left side shows a and b with the worker group open. The right side shows pair and the collapsed worker.](../examples/output-svg/19-aggregate.json.svg)

| Operation | What it replaces | What the view shows |
|---|---|---|
| Aggregate | Selected nodes that share a parent or are all at the top level | One node with a new ID (`pair`) |
| Collapse | An existing group and all its descendants | One node with the group's ID (`right_worker`) and text (`worker`) |

At a collapsed group or a multi-node aggregate, edges merge when their visible source, target, ports, class, label text and dimensions match. The two `"data"` edges merge. The `"control"` edge stays separate.

Set `show_members` independently on each replacement node. In the [member detail example](../examples/input-json/27-member-detail.json), Pool A and Storage show their original nodes. Pool B uses the default compact display.

```json
{
  "view": {
    "aggregates": [
      {"id": "Pool A", "members": ["W01", "W02", "W03", "W04"], "width": 144, "height": 112, "show_members": true},
      {"id": "Pool B", "members": ["W05", "W06"], "width": 144, "height": 48}
    ],
    "collapsed_groups": [
      {"id": "db", "width": 210, "height": 96, "show_members": true}
    ]
  }
}
```

The visible replacement's setting controls its member grid. Internal edges stay hidden. Automatic width fits the wider of the title and the grid, including the space reserved by `member_width_ratio`. A fixed width with automatic height lets wider columns share the space left by narrow ones. The title and all member rows contribute to automatic height. With both dimensions fixed the renderer fits the natural grid into the available space by scaling it uniformly.

## Response

Coordinates start at the top left of the canvas. `x` increases to the right and `y` increases downward. A `point` is a pair of numbers `[x, y]`.

| JSON field path | Type | Meaning |
|---|---|---|
| `$.version` | integer | Always `1`. |
| `$.width` | number | Final canvas width including labels. |
| `$.height` | number | Final canvas height including labels. |
| `$.nodes` | object[] | Visible [node rectangles](#node-and-group-rectangles). |
| `$.groups` | object[] | Visible [group rectangles](#node-and-group-rectangles). |
| `$.edges` | object[] | Visible [edge paths](#edge-paths) and their labels. |
| `$.jumps` | object[] | [Crossing marks](#arcs-and-gaps-at-crossings). Omitted when `$.options.line_jump` is `none`. |
| `$.view` | object | [Regions and bundles](#regions-and-bundles), [drawing order](#drawing-order) and [index mappings](#original-id-lookup). Present only for a request with a `$.view` object. |

Without a view, `$.nodes`, `$.groups` and `$.edges` preserve the order of their respective request arrays. With a view, use `$.view.origins` to map visible items to the request.

### Node and group rectangles

| JSON field path | Type | Meaning |
|---|---|---|
| `$.nodes[].id` | string | Visible node ID. |
| `$.nodes[].text` | string | Display text, omitted when it matches the ID. |
| `$.nodes[].lines` | string[] | Display lines when automatic wrapping adds lines. The original text stays in `text` or `id`. |
| `$.nodes[].x` | number | Left edge of the node. |
| `$.nodes[].y` | number | Top edge of the node. |
| `$.nodes[].width` | number | Node width. |
| `$.nodes[].height` | number | Node height. |
| `$.groups[].id` | string | Visible group ID. |
| `$.groups[].text` | string | Group title, omitted when it matches the ID. |
| `$.groups[].x` | number | Left edge of the group. |
| `$.groups[].y` | number | Top edge of the group. |
| `$.groups[].width` | number | Group width. |
| `$.groups[].height` | number | Group height. |

### Edge paths

| JSON field path | Type | Meaning |
|---|---|---|
| `$.edges[].id` | integer | Index in the response `$.edges` array. |
| `$.edges[].source` | string | Visible source node ID. |
| `$.edges[].target` | string | Visible target node ID. |
| `$.edges[].points` | point[] | Complete path from source to target, including bends. |
| `$.edges[].label` | object | [Placed label](#placed-labels). Omitted for unlabeled edges. |

Segment `i` runs from `$.edges[].points[i]` to `$.edges[].points[i + 1]`. Labels and jumps use the same segment indices.

### Placed labels

| JSON field path | Type | Meaning |
|---|---|---|
| `$.edges[].label.text` | string[] | Original lines, even when the request used a single string. |
| `$.edges[].label.lines` | string[] | Display lines when automatic wrapping adds lines. Otherwise use `text`. |
| `$.edges[].label.x` | number | Left edge of the label. |
| `$.edges[].label.y` | number | Top edge of the label. |
| `$.edges[].label.width` | number | Final width including padding. |
| `$.edges[].label.height` | number | Final height including padding. |
| `$.edges[].label.segment` | integer | Index of the [path segment](#edge-paths) that carries the label. |
| `$.edges[].label.anchor` | point | Attachment point on that segment. |
| `$.edges[].label.leader` | point[] | Two points from the anchor to the nearest point on the label. Omitted for adjacent labels. |

### Arcs and gaps at crossings

| JSON field path | Type | Meaning |
|---|---|---|
| `$.jumps[].edge` | integer | Index of the edge to decorate in the response `$.edges` array. |
| `$.jumps[].segment` | integer | Index of the [path segment](#edge-paths) to decorate. |
| `$.jumps[].center` | point | Original crossing of two orthogonal paths. |
| `$.jumps[].radius` | number | Actual radius or half the gap width. It can be smaller than `$.options.jump_radius`. |
| `$.jumps[].style` | enum | `"arc"` for a semicircle or `"gap"` for a break. An arc can become a gap when space is limited. |
| `$.jumps[].side` | enum | The arc curves toward the `"left"`, `"right"`, `"top"` or `"bottom"` of the canvas. Ignore for gaps. |

Jumps follow edge order, segment order and distance from the start of each segment. Straight routing returns `[]` when jumps are enabled. Endpoints, branches and shared segments produce no jumps.

To draw a [crossing](../examples/input-json/15-crossings.json), measure one radius on each side of the center along the segment. Replace that interval with a semicircle or leave a gap. For a clear arc, first trace it with a wider stroke in the background color.

### Regions and bundles

| JSON field path | Type | Meaning |
|---|---|---|
| `$.view.regions` | object[] | One region per requested membership set. |
| `$.view.regions[].id` | string | Set ID from `$.view.memberships[].id`. |
| `$.view.regions[].members` | string[] | Visible member node IDs. |
| `$.view.regions[].anchor` | string or null | ID of a generated 96 × 40 marker node, or `null` for a region drawn with rectangles. |
| `$.view.regions[].areas` | object[] | Rectangles that cover the members. Empty when the set uses a marker. |
| `$.view.regions[].areas[].x` | number | Left edge of the rectangle. |
| `$.view.regions[].areas[].y` | number | Top edge of the rectangle. |
| `$.view.regions[].areas[].width` | number | Rectangle width. |
| `$.view.regions[].areas[].height` | number | Rectangle height. |
| `$.view.regions[].z` | integer | Drawing layer for the region, `20`. |
| `$.view.bundles` | object[] | Shared straight segments. Empty with `$.options.bundling` set to `off` or `$.options.routing` set to `straight`. |
| `$.view.bundles[].start` | point | Start of the shared segment. |
| `$.view.bundles[].end` | point | End of the shared segment. |
| `$.view.bundles[].edges` | integer[] | Indices of visible edges that share this segment. Each edge retains its complete path. |

### Drawing order

Draw lower layers first. The application chooses colors and opacity.

| JSON field path | Type | Value | Meaning |
|---|---|---|---|
| `$.view.layers` | object | — | Suggested drawing order. |
| `$.view.layers.groups` | integer | `10` | Group backgrounds. |
| `$.view.layers.regions` | integer | `20` | Membership regions. |
| `$.view.layers.links` | integer | `30` | Membership guides. |
| `$.view.layers.flows` | integer | `40` | Communication paths. |
| `$.view.layers.nodes` | integer | `50` | Node rectangles. |
| `$.view.layers.labels` | integer | `60` | Labels. |

### Original ID lookup

Use the request index to find a visible item or the response index to find its original items.
Each entry in `$.view.origins.edge_map` or `$.view.origins.group_map` has exactly one key.

| JSON field path | Type | Indexed by | Value |
|---|---|---|---|
| `$.view.origins` | object | — | Mappings between request and response arrays. |
| `$.view.origins.node_map` | integer[] | Request node | Response node index. |
| `$.view.origins.edge_map` | object[] | Request edge | A visible edge or its containing node. |
| `$.view.origins.edge_map[].edge` | integer | Request edge | Response edge index for a visible edge. |
| `$.view.origins.edge_map[].node` | integer | Request edge | Response node index for a hidden internal edge. |
| `$.view.origins.group_map` | object[] | Request group | A visible group or its replacement node. |
| `$.view.origins.group_map[].group` | integer | Request group | Response group index for a visible group. |
| `$.view.origins.group_map[].node` | integer | Request group | Response node index for a collapsed group. |
| `$.view.origins.nodes` | integer[][] | Response node | Request node indices. |
| `$.view.origins.collapsed_groups` | integer[][] | Response node | Request group indices represented by this node. |
| `$.view.origins.internal_edges` | integer[][] | Response node | Request edge indices hidden inside this node. |
| `$.view.origins.edges` | integer[][] | Response edge | Request edge indices. |
| `$.view.origins.groups` | integer[] | Response group | Request group index. |

Generated markers and membership edges have empty reverse mappings.

In the [aggregation example](../examples/input-json/19-aggregate.json), `$.view.origins.edges[6]` is `[6, 7]` for the merged data edges. `$.view.origins.edge_map[11]` is `{"node": 0}` for the edge inside `right_worker`.
