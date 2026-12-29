// Map the JSON v1 layout settings and logical views to the public Rust API.
import { array, fields, integer, number, str, variant } from "./rust.mjs";

const directions = { TB: "TopToBottom", BT: "BottomToTop", LR: "LeftToRight", RL: "RightToLeft" };
const distances = [
  "jump_radius", "node_spacing", "rank_spacing", "edge_spacing", "port_spacing",
  "edge_label_gap", "edge_label_clearance", "edge_label_end_gap", "arrow_size",
  "corner_radius", "edge_label_anchor_radius", "group_lane_padding",
];

export function options(input = {}) {
  const setters = [];
  for (const [key, value] of Object.entries(input)) {
    if (value == null) continue;
    if (key === "direction" && Object.hasOwn(directions, value)) {
      setters.push(`.direction(Direction::${directions[value]})`);
    } else if (["routing", "line_jump", "bundling"].includes(key)) {
      setters.push(`.${key}(${variant(key)}::${variant(value)})`);
    } else if (key === "columns") {
      setters.push(`.algorithm(Algorithm::Grid { columns: ${integer(value)} })`);
    } else if (key === "group_lane_limit") {
      setters.push(`.group_lane_limit(${integer(value)})`);
    } else if (distances.includes(key)) {
      setters.push(`.${key}(${number(value)})`);
    } else {
      throw new Error(`Unsupported option ${key}=${value}`);
    }
  }
  return setters.length ? `LayoutOptions::default()${setters.join("")}` : "";
}

export function constraints(rules, target) {
  return rules.map(rule => {
    switch (rule.type) {
      case "pin":
        fields(rule, "type id x y");
        return `${target}.pin(${str(rule.id)}, ${number(rule.x)}, ${number(rule.y)})?;`;
      case "align":
      case "order":
        fields(rule, "type axis items");
        return `${target}.${rule.type}(Axis::${variant(rule.axis)}, &${array(rule.items.map(str))})?;`;
      case "equal_size":
        fields(rule, "type items");
        return `${target}.equal_group_size(&${array(rule.items.map(str))})?;`;
      default:
        throw new Error(`Unsupported constraint ${rule.type}`);
    }
  }).join("\n");
}

function proxySize({ width, height }) {
  const defaults = "ViewSpec::DEFAULT_PROXY_SIZE";
  if (width == null && height == null) return defaults;
  const w = width == null ? `${defaults}.width` : number(width);
  const h = height == null ? `${defaults}.height` : number(height);
  return `Size { width: ${w}, height: ${h} }`;
}

export function viewSpec(view, edges, diagram) {
  fields(view, "memberships shared aggregates collapsed_groups");
  const graph = diagram ? "diagram.as_graph()" : "graph";
  const ids = members => `&${array(members.map(str))}.map(|name| ${graph}.node_id(name).unwrap())`;
  const lines = [];
  for (const set of view.memberships ?? []) {
    fields(set, "id members");
    lines.push(`spec.add_membership(${str(set.id)}, ${ids(set.members)})?;`);
  }
  for (const shared of view.shared ?? []) {
    fields(shared, "id members");
    lines.push(`graph.place_shared(graph.node_id(${str(shared.id)}).unwrap(), ${ids(shared.members)})?;`);
  }
  for (const proxy of view.aggregates ?? []) {
    fields(proxy, "id members width height show_members");
    lines.push(`spec.aggregate(${str(proxy.id)}, ${ids(proxy.members)}, ${proxySize(proxy)})?;`);
  }
  for (const group of view.collapsed_groups ?? []) {
    if (typeof group === "string") {
      lines.push(`spec.collapse_group(graph.group_id(${str(group)}).unwrap())?;`);
    } else {
      fields(group, "id width height show_members");
      lines.push(`spec.collapse_with_size(graph.group_id(${str(group.id)}).unwrap(), ${proxySize(group)})?;`);
    }
  }
  const mutable = (!diagram && edges.length) || lines.some(line => line.startsWith("spec."));
  return [`let ${mutable ? "mut " : ""}spec = ViewSpec::new();`, ...lines].join("\n");
}
