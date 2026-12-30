// Use Diagram for ordinary drawings. Preserve Graph IDs when ports, custom
// titles or view contacts need direct access to the underlying graph.
import { graph } from "./graph.mjs";
import { array, str } from "./rust.mjs";
import { edgeStyles, presentation } from "./styles.mjs";

function supportsDiagram({ groups, edges, view, constraints, style }) {
  return !groups.some(g => g.text != null && g.text !== g.id)
    && !view?.aggregates?.some(a => a.text != null || a.text_layout || typeof a.width !== "number" || typeof a.height !== "number")
    && !view?.shared?.length && !view?.memberships?.length && !view?.collapsed_groups?.length
    && !constraints.some(c => c.type === "pin")
    && !style?.some(r => r.membership_label)
    && !edges.some(e => e.from || e.to || e.from_port || e.to_port || (view && e.class != null)
      || e.label?.width != null || e.label?.height != null || e.label?.text_layout
      || (Array.isArray(e.label?.text) && !e.label.text.length));
}

function memberNames(view) {
  const enabled = new Set();
  for (const item of [...(view?.aggregates ?? []), ...(view?.collapsed_groups ?? [])]) {
    if (item.show_members) enabled.add(item.id);
    else enabled.delete(item.id ?? item);
  }
  return [...enabled];
}

function namedStyles(items, style, target) {
  const changes = new Map();
  for (const name of new Set(items)) {
    const chain = style(name);
    if (!chain) continue;
    if (!changes.has(chain)) changes.set(chain, []);
    changes.get(chain).push(str(name));
  }
  if (!changes.size) return "";
  return `match name.as_str() {
    ${[...changes].map(([chain, names]) => `${names.join(" | ")} => { ${target}${chain}; }`).join("\n")}
    _ => {}
  }`;
}

function diagramView(request, ctx) {
  const aggregates = request.view.aggregates ?? [];
  const members = memberNames(request.view);
  const styles = namedStyles(aggregates.map(item => item.id), id => ctx.style("nodes", id),
    "view.styles.node(i)");
  const edges = edgeStyles(request, true);
  const mutable = members.length || styles || edges;
  return [
    `let ${mutable ? "mut " : ""}view = diagram.view(&spec)?;`,
    ...members.map(id => `view.show_members_for(${str(id)}, true);`),
    styles && `for i in 0..view.layout().node_names.len() {
      let name = &view.layout().node_names[i];
      ${styles}
    }`,
    edges,
  ];
}

function labels(items) {
  return array(items.map(item => str(item.text ?? item.id)));
}

function viewLabel(kind, items) {
  const aliases = items.filter(item => item.text != null && item.text !== item.id);
  const name = `view.${kind}_names[i].as_str()`;
  if (!aliases.length) return `|i| ${name}`;
  const arms = aliases.map(item => `${str(item.id)} => ${str(item.text)},`);
  return `|i| match ${name} { ${arms.join("\n")} name => name, }`;
}

// Original and visible IDs can differ. Project measured text by origin, and
// retain member labels and styles separately for the grid inside each proxy.
function svg(request, ctx, output) {
  const { nodes, groups, view } = request;
  const members = memberNames(view);
  const body = [];
  const styles = [ctx.defaults];
  const memberStyles = [];
  if (groups.length) {
    styles.push(view
      ? `for (i, &original) in view.origins.groups.iter().enumerate() {
          styles.group(i).text_layout(titles[original].clone());
        }`
      : `for (i, title) in titles.into_iter().enumerate() { styles.group(i).text_layout(title); }`);
  }
  if (ctx.nodeLayouts) {
    if (view) {
      if (members.length) memberStyles.push("for (i, text) in &node_layouts { members.node(*i).text_layout(text.clone()); }");
      const original = members.length ? "*original" : "original";
      styles.push(`for (original, text) in ${members.length ? "&" : ""}node_layouts {
        let i = view.origins.node_map[${original}];
        if graph.node_id(&view.node_names[i]) == Some(${original}) { styles.node(i).text_layout(text${members.length ? ".clone()" : ""}); }
      }`);
    } else styles.push("for (i, text) in node_layouts { styles.node(i).text_layout(text); }");
  }
  if (ctx.proxyLayouts) {
    styles.push(`for (name, text) in proxy_layouts {
      if let Some(i) = view.node_names.iter().position(|id| id == name) {
        styles.node(i).text_layout(text);
      }
    }`);
  }
  if (ctx.edgeLayouts) {
    styles.push(view
      ? `for (original, text) in edge_layouts {
          if let EdgeTarget::Visible(i) = view.origins.edge_map[original]
             && view.origins.edges[i].first() == Some(&original) { styles.edge(i).text_layout(text); }
        }`
      : "for (i, text) in edge_layouts { styles.edge(i).text_layout(text); }");
  }
  if (view) {
    for (const kind of ["node", "group"]) {
      const key = kind + "s";
      const names = (request.style ?? []).flatMap(r => r[key] ?? []);
      const match = namedStyles(names, id => ctx.style(key, id), `styles.${kind}(i)`);
      if (match) styles.push(`for (i, name) in view.${kind}_names.iter().enumerate() { ${match} }`);
    }
    if (members.length) {
      nodes.forEach(({ id }, i) => {
        const chain = ctx.style("nodes", id);
        if (chain) memberStyles.push(`members.node(${i})${chain};`);
      });
    }
  } else {
    for (const kind of ["node", "group"]) {
      request[kind + "s"].forEach(({ id }, i) => {
        const chain = ctx.style(kind + "s", id);
        if (chain) styles.push(`styles.${kind}(${i})${chain};`);
      });
    }
  }
  styles.push(edgeStyles(request, false));
  body.push(`let ${styles.some(Boolean) ? "mut " : ""}styles = Styles::default();`, ...styles);
  if (view) {
    const nodeText = viewLabel("node", [...nodes, ...groups, ...(view.aggregates ?? [])]);
    const groupText = viewLabel("group", groups);
    body.push(`let mut svg = Svg::new(&view.geometry, &styles, ${nodeText}, ${groupText});
      svg.regions = &view.regions;`);
    if (members.length) {
      body.push(`let ${memberStyles.length ? "mut " : ""}members = Styles::default();`,
        memberStyles.join("\n"), `let labels = ${labels(nodes)};`,
        `for (i, name) in view.node_names.iter().enumerate() {
          if ${array(members.map(str))}.contains(&name.as_str()) {
            svg.add_member_grid(&view, i, |id| labels[id], &members)?;
          }
        }`);
    }
  } else {
    const lookup = (items, name) => {
      if (!items.length) return '|_| ""';
      body.push(`let ${name} = ${labels(items)};`);
      return `|i| ${name}[i]`;
    };
    body.push(`let svg = Svg::new(&layout, &styles, ${lookup(nodes, "nodes")}, ${lookup(groups, "groups")});`);
  }
  body.push(`std::fs::write(${str(output)}, svg.to_string())?;`);
  return body;
}

export function draw(request, output) {
  const ctx = presentation(request, supportsDiagram(request));
  const body = graph(request, ctx);
  if (ctx.diagram) {
    if (request.view) body.push(...diagramView(request, ctx));
    body.push(`${request.view ? "view" : "diagram"}.save_as(${str(output)})?;`);
  } else {
    body.push(...svg(request, ctx, output));
  }
  return body.filter(Boolean);
}
