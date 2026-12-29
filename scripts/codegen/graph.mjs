// Build each graph in JSON insertion order. Reuse the same sequence for both programs.
import { constraints, options, viewSpec } from "./layout.mjs";
import { array, calls, fields, number, str, variant } from "./rust.mjs";

function config(kind, defaults, item, dimensions = {}) {
  const values = {};
  for (const metrics of [defaults?.text_layout, item.text_layout]) {
    if (!metrics) continue;
    fields(metrics, "font_size line_height padding_x padding_y baseline_em");
    for (const [key, value] of Object.entries(metrics)) {
      if (value != null) values[key] = number(value);
    }
  }
  if (kind === "group" && values.font_size && !values.line_height) {
    values.line_height = `TextConfig::group().line_height + (${values.font_size} - TextConfig::group().font_size)`;
  }
  const props = Object.entries({ ...dimensions, ...values }).map(([key, value]) => `${key}: ${value}`);
  const base = `TextConfig::${kind}()`;
  if (!props.length) return base;
  if (props.length < 7) props.push(`..${base}`);
  return `TextConfig { ${props.join(", ")} }`;
}

function groups({ groups, group_defaults }, ctx) {
  fields(group_defaults, "text_layout");
  const rows = groups.map(group => {
    fields(group, "id text parent text_layout");
    const settings = config("group", group_defaults, group);
    const alias = group.text != null && group.text !== group.id;
    const measured = alias || settings !== "TextConfig::group()";
    return {
      args: [str(group.id), ...(alias ? [str(group.text)] : [])],
      emit([id, text]) {
        if (ctx.diagram) {
          const add = measured ? `add_text_group(${id}, &${settings})` : `add_group(${id})`;
          return `diagram.${add}?${ctx.style("groups", group.id)};`;
        }
        if (!measured && !ctx.svg) return `graph.add_group(${id})?;`;
        return [
          `let title = TextLayout::measure(${alias ? text : id}, &${settings})?;`,
          `graph.add_group_with_title(${id}, &title)?;`,
          ctx.svg && "titles.push(title);",
        ].filter(Boolean).join("\n");
      },
    };
  });
  const parents = groups.filter(g => g.parent != null).map(g =>
    `${ctx.target}.set_parent(${str(g.id)}, ${str(g.parent)})?;`);
  return [ctx.svg && groups.length > 0 && `let mut titles = Vec::with_capacity(${groups.length});`,
    calls(rows, ["name", "text"]), ...parents].filter(Boolean).join("\n");
}

function dimension(size) {
  return size === "auto" ? "Dimension::Auto" : `Dimension::Fixed(${size})`;
}

function nodes({ nodes, node_defaults: defaults }, ctx) {
  fields(defaults, "width height text_layout");
  const rows = nodes.map(node => {
    fields(node, "id text parent width height text_layout");
    const length = axis => {
      const value = node[axis] ?? defaults[axis];
      if (value == null) return `Graph::DEFAULT_NODE_SIZE.${axis}`;
      return value === "auto" ? value : number(value);
    };
    const w = length("width"), h = length("height");
    const text = node.text ?? node.id;
    const measure = w === "auto" || h === "auto" || defaults.text_layout || node.text_layout || text.includes("\n");
    const alias = (ctx.diagram || measure) && text !== node.id;
    if (measure && ctx.svg) ctx.nodeLayouts = true;
    return {
      args: [str(node.id), ...(alias ? [str(text)] : [])],
      emit([id, label]) {
        const lines = [];
        const display = alias ? label : id;
        const size = `${w}, ${h}`;
        if (measure) {
          const settings = config("node", defaults, node, { width: dimension(w), height: dimension(h) });
          if (ctx.diagram) {
            lines.push(`diagram.add_text_node(${id}, ${display}, &${settings})?${ctx.style("nodes", node.id)};`);
          } else {
            lines.push(`let text = TextLayout::measure(${display}, &${settings})?;`,
              `${ctx.svg ? "let node = " : ""}graph.add_node(${id}, text.size.width, text.size.height)?;`);
            if (ctx.svg) lines.push("node_layouts.push((node, text));");
          }
        } else if (ctx.diagram) {
          const add = alias ? `add_labeled_node(${id}, ${size}, ${display})` : `add_node(${id}, ${size})`;
          lines.push(`diagram.${add}?${ctx.style("nodes", node.id)};`);
        } else if (w.startsWith("Graph::") && h.startsWith("Graph::")) {
          lines.push(`graph.add_default_node(${id})?;`);
        } else {
          lines.push(`graph.add_node(${id}, ${size})?;`);
        }
        if (node.parent != null) lines.push(`${ctx.target}.set_parent(${id}, ${str(node.parent)})?;`);
        return lines.join("\n");
      },
    };
  });
  return [ctx.nodeLayouts && "let mut node_layouts = Vec::new();",
    calls(rows, ["name", "label"])].filter(Boolean).join("\n");
}

function port(value) {
  if (!value) return "None";
  fields(value, "side offset");
  return `Some(Port { side: Side::${variant(value.side)}, offset: ${number(value.offset)} })`;
}

function edgeLabel(label, ctx) {
  const lines = [label.text].flat();
  const init = `EdgeLabel::new(${lines.length ? array(lines.map(str)) : "[] as [&str; 0]"})`;
  const { width, height, text_layout } = label;
  if (!lines.length || (width == null && height == null && !text_layout)) {
    return `graph.set_edge_label(edge, ${init})?;`;
  }
  const body = [`let mut label = ${init};`];
  if (text_layout || width === "auto" || height === "auto") {
    const settings = config("edge_label", null, label);
    const w = width == null || width === "auto" ? "Dimension::Auto" : dimension(number(width));
    const h = height == null ? "Dimension::Fixed(config.natural_size(&label.text).height)"
      : height === "auto" ? "Dimension::Auto" : dimension(number(height));
    body.push(`let mut config = ${settings};`, `config.width = ${w};`, `config.height = ${h};`,
      'let text = TextLayout::measure(&label.text.join("\\n"), &config)?;', "label.size = text.size;");
    if (ctx.svg) {
      ctx.edgeLayouts = true;
      body.push("edge_layouts.push((edge, text));");
    }
  } else {
    if (width != null) body.push(`label.size.width = ${number(width)};`);
    if (height != null) body.push(`label.size.height = ${number(height)};`);
  }
  return [...body, "graph.set_edge_label(edge, label)?;"].join("\n");
}

function edges({ edges, view }, ctx) {
  const rows = edges.map((edge, index) => {
    fields(edge, "source target from_port to_port from to label class");
    const { label } = edge;
    if (label) fields(label, "text width height text_layout");
    const extra = [];
    if (view && edge.class != null) extra.push(`spec.set_edge_class(edge, ${str(edge.class)});`);
    if (label && !ctx.diagram) extra.push(edgeLabel(label, ctx));
    const from = edge.from_port ?? edge.from, to = edge.to_port ?? edge.to;
    if (from || to) extra.push(`graph.set_ports(edge, ${port(from)}, ${port(to)})?;`);
    return {
      args: [str(edge.source), str(edge.target)],
      emit([a, b]) {
        if (ctx.diagram) {
          const add = label ? `add_labeled_edge(${a}, ${b}, ${str([label.text].flat().join("\n"))})`
            : `add_edge(${a}, ${b})`;
          return `diagram.${add}?${view ? "" : ctx.style("edges", index)};`;
        }
        const add = view ? `spec.add_edge(&mut graph, ${a}, ${b})?;` : `graph.add_edge(${a}, ${b})?;`;
        return extra.length ? [`let edge = ${add}`, ...extra].join("\n") : add;
      },
    };
  });
  return [ctx.edgeLayouts && "let mut edge_layouts = Vec::new();",
    calls(rows, ["source", "target"])].filter(Boolean).join("\n");
}

export function graph(request, ctx) {
  fields(request, "version nodes node_defaults groups group_defaults edges options constraints view style");
  if ((request.version ?? 1) !== 1) throw new Error("Expected a JSON v1 example");
  const { diagram } = ctx;
  const { view } = request;
  const target = ctx.target = diagram ? "diagram" : "graph";
  const mutable = request.groups.length || request.nodes.length || request.edges.length
    || request.constraints.length || (diagram && (request.style?.length || Object.keys(request.options).length));
  const settings = options(request.options);
  const body = [
    `let ${mutable ? "mut " : ""}${target} = ${diagram ? "Diagram" : "Graph"}::new();`,
    diagram && settings && `diagram.options = ${settings};`,
    diagram && ctx.defaults,
    groups(request, ctx),
    nodes(request, ctx),
    view && viewSpec(view, request.edges, diagram),
    edges(request, ctx),
    constraints(request.constraints, target),
  ];
  if (!diagram) {
    if (settings) body.push(`let options = ${settings};`);
    if (view) body.push(`let view = graph.layout_view(&spec, &${settings ? "options" : "LayoutOptions::default()"})?;`);
    else body.push(`let layout = graph.${settings ? "layout_with(&options)" : "layout()"}?;`);
  }
  return body.filter(Boolean);
}
