// Resolve presentation rules per property. Keep edge rules in order for merged paths.
import { array, fields, integer, number, str, variant } from "./rust.mjs";

const properties = {
  icon: name => `Icon::${variant(name)}`,
  icon_position: name => `IconPosition::${variant(name)}`,
  fill: str, stroke: str, stroke_width: number, color: str,
  dashed: value => {
    if (typeof value !== "boolean") throw new Error("Expected dashed to be a boolean");
    return String(value);
  },
};

function setters(rules) {
  const values = new Map();
  for (const rule of rules) {
    for (const [key, literal] of Object.entries(properties)) {
      if (rule[key] != null) values.set(key, literal(rule[key]));
    }
  }
  return [...values].map(([key, value]) => `.${key}(${value})`).join("");
}

const numeric = [
  "margin min_width min_height node_radius node_stroke_width node_fill_opacity",
  "group_radius group_stroke_width group_stroke_opacity group_fill_opacity",
  "edge_width edge_label_radius jump_halo leader_radius icon_size icon_gap icon_stroke_width",
  "icon_cross_ratio icon_width_ratio icon_height_ratio member_spacing member_rank_spacing",
  "member_header_ratio member_header_max member_width_ratio member_height_ratio",
  "region_radius region_fill_opacity",
].join(" ").split(" ");
const colors = ["node_color", "node_background", "edge_color", "edge_label_color", "leader_color"];

function renderSettings(rule, target) {
  const config = target === "diagram" ? "diagram.render_config()" : "styles.render";
  const lines = [];
  if (rule.background != null) lines.push(`${target}.background(${str(rule.background)});`);
  function paint(field, value) {
    if (/^#(?:[\da-f]{3}|[\da-f]{6})$/i.test(value)) lines.push(`${config}.${field} = ${str(value)}.into();`);
  }
  for (const [key, value] of Object.entries(rule.render ?? {})) {
    if (value == null) continue;
    if (colors.includes(key)) paint(key, value);
    else if (key === "palette") value.forEach((v, i) => paint(`palette[${i}]`, v));
    else if (key === "font_family") lines.push(`${config}.font_family = ${str(value)}.into();`);
    else if (numeric.includes(key)) lines.push(`${config}.${key} = ${number(value)};`);
    else if (["node_font_weight", "group_font_weight", "edge_label_font_weight"].includes(key)) {
      lines.push(`${config}.${key} = ${integer(value)};`);
    } else if (["edge_dash", "leader_dash", "region_dash"].includes(key)) {
      lines.push(`${config}.${key} = ${array(value.map(number))};`);
    } else throw new Error(`Unsupported render field ${key}`);
  }
  const label = rule.membership_label ?? {};
  fields(label, "font_size margin_x gap padding_x ascent_em descent_em width_factor");
  for (const [key, value] of Object.entries(label)) {
    if (value != null) lines.push(`styles.membership_label.${key} = ${number(value)};`);
  }
  return lines;
}

export function presentation(request, diagram) {
  const rules = request.style ?? [];
  for (const rule of rules) {
    fields(rule, `nodes groups edges background render membership_label ${Object.keys(properties).join(" ")}`);
  }
  return {
    diagram, svg: !diagram,
    style: (kind, id) => setters(rules.filter(rule => rule[kind]?.includes(id))),
    defaults: rules.flatMap(rule => renderSettings(rule, diagram ? "diagram" : "styles")).join("\n"),
  };
}

// Multiple original edges can share a single visible route. Apply rules after projection.
export function edgeStyles(request, diagram) {
  const target = diagram ? "view.styles" : "styles";
  const origin = diagram ? "view.layout()" : "view";
  const lines = [];
  for (const rule of request.style ?? []) {
    const changes = setters([rule]);
    const ids = (rule.edges ?? []).map(integer).filter(i => i < request.edges.length);
    if (!ids.length || !changes) continue;
    const apply = id => `${target}.edge(${id})${changes};`;
    const update = id => request.view
      ? `if let EdgeTarget::Visible(edge) = ${origin}.origins.edge_map[${id}] { ${apply("edge")} }`
      : apply(id);
    if (ids.length === 1) lines.push(update(ids[0]));
    else {
      const consecutive = ids.every((id, i) => Number(id) === Number(ids[0]) + i);
      const range = consecutive ? `${ids[0]}..=${ids.at(-1)}` : array(ids);
      lines.push(`for original in ${range} { ${update("original")} }`);
    }
  }
  return lines.join("\n");
}
