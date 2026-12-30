// Emit text dimensions and metrics shared by original and replacement nodes.
import { fields, number } from "./rust.mjs";

export function config(kind, defaults, item, dimensions = {}) {
  const values = {};
  for (const metrics of [defaults?.text_layout, item.text_layout]) {
    if (!metrics) continue;
    fields(metrics, "font_size line_height padding_x padding_y baseline_em");
    for (const [key, value] of Object.entries(metrics)) {
      if (value != null) values[key] = number(value);
    }
  }
  if (kind !== "edge_label" && values.font_size && !values.line_height) {
    values.line_height = `TextConfig::${kind}().line_height + (${values.font_size} - TextConfig::${kind}().font_size)`;
  }
  const props = Object.entries({ ...dimensions, ...values }).map(([key, value]) => `${key}: ${value}`);
  const base = `TextConfig::${kind}()`;
  if (!props.length) return base;
  if (props.length < 7) props.push(`..${base}`);
  return `TextConfig { ${props.join(", ")} }`;
}

export function dimension(size) {
  return size === "auto" ? "Dimension::Auto" : `Dimension::Fixed(${size})`;
}

