// Share the source paths and Cargo target names between codegen and the gallery.
import { readdirSync } from "node:fs";

export const root = new URL("../../", import.meta.url);

export function examples(format) {
  const dir = `examples/input-${format}/`;
  const files = readdirSync(new URL(dir, root)).filter(file => file.endsWith(`.${format}`));
  const names = new Set();
  return files.sort().map(file => {
    const key = file.replace(/^\d+-/, "");
    const entry = { key, format, input: dir + file, svg: file + ".svg" };
    if (format !== "json") return entry;

    const stem = key.slice(0, -5);
    const layout = stem.replaceAll("-", "_");
    const draw = `draw_${layout}`;
    if (!/^[a-z][a-z0-9_]*$/.test(layout) || names.has(layout) || names.has(draw)) {
      throw new Error(`Invalid or duplicate Rust example name for ${file}`);
    }
    names.add(layout);
    names.add(draw);
    return { ...entry, layout, draw, output: `${stem}.svg` };
  });
}
