// Render measured graphs using the same SVG primitives for all three layout engines.
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
import { execFileSync } from "node:child_process";
import { render } from "../../scripts/gallery/render.mjs";
import { loadPele } from "../engines/pele.mjs";
import { alignment, metrics } from "./metrics.mjs";

const [, , pele, worker, out] = process.argv;
const started = Number(process.env.TOPOLAYOUT_BENCH_START ?? Date.now() / 1000);
function progress(message) {
  const elapsed = Math.floor(Date.now() / 1000 - started);
  const minutes = String(Math.floor(elapsed / 60)).padStart(2, "0");
  const seconds = String(elapsed % 60).padStart(2, "0");
  console.error(`[${minutes}:${seconds}] ${message}`);
}
const runPele = await loadPele(pele);
// Map benchmark case IDs to the public input files.
const cases = {
  T01_empty: "22-empty", T02_single: "21-single", T03_chain: "04-chain", T04_diamond: "03-diamond",
  T05_fan_out: "05-fan-out", T06_fan_in: "06-fan-in", T07_tree: "02-tree", T08_dag: "07-dag",
  T09_long: "08-long-edges", T10_cycle: "09-cycle", T11_loops: "10-self-loops",
  T12_parallel: "11-parallel", T13_bidirectional: "12-bidirectional", T14_disconnected: "13-disconnected",
  T15_mixed: "14-mixed-sizes", T16_dense: "15-crossings", T17_hardware: "16-hardware", T18_channels: "20-channels",
};
const comparisons = {};
const rectangle = ({x, y, width, height}) => [x, y, width, height];

// Keep the input order for the geometry and alignment measurements.
function numeric(name, input, layout) {
  const ids = new Map(input.nodes.map((node, i) => [node.id, i]));
  const groups = layout.groups.map(g => ({
    id: g.id, bounds: rectangle(g),
    members: input.nodes.flatMap((node, i) => node.parent === g.id ? [i] : []),
  }));
  const edges = layout.edges.map(e => [ids.get(e.source), ids.get(e.target), ...e.points.flat()]);
  if (layout.nodes.length !== input.nodes.length || layout.nodes.some((n, i) => n.id !== input.nodes[i].id)
      || edges.length !== input.edges.length || edges.some(([a, b, ...p], i) =>
        p.length < 4 || a !== ids.get(input.edges[i].source) || b !== ids.get(input.edges[i].target))) {
    throw Error(`Incomplete or reordered geometry for ${name}`);
  }
  return {
    name, width: layout.width, height: layout.height, groups, edges,
    nodes: layout.nodes.map(rectangle), jumps: layout.jumps ?? [],
  };
}

// Keep device and group colors consistent across engines and renderers.
function groupColors(groups,labels) {
  const palette=[["#eef8f6","#1c7a70"],["#eef4fe","#4267ad"]];
  const colors=Object.fromEntries(labels.map(id=>[id,{fill:"#f4f2fc",stroke:"#8265b5"}]));
  groups.forEach(({id,members},i)=>{
    const [fill,stroke]=palette[i%palette.length];
    colors[id]={fill,stroke};
    for(const j of members)colors[labels[j]]={fill:"#fff",stroke};
  });
  return colors;
}

// All three engines accept independent orthogonal routes. Keep bus routing
// separate so intentional trunks never enter the overlap comparison.
const engines = {topolayout: "topolayout", pele: "Pele", shoal: "Shoal"};
const results = [];
const index = ["# Layout comparison", "", `| Example | ${Object.values(engines).join(" | ")} |`, "|---|---|---|---|"];
for (const engine of Object.keys(engines)) mkdirSync(join(out, engine), {recursive: true});
const inputs = Object.entries(cases);
for (const [caseIndex, [name, basename]] of inputs.entries()) {
  const slug = basename.replace(/^\d+-/, "");
  const input = JSON.parse(readFileSync(new URL(`../../examples/input-json/${basename}.json`, import.meta.url)));
  input.options = {...input.options, bundling: "off", port_spacing: 16};
  const labels = input.nodes.map(n => n.id);
  const record = comparisons[name] = { labels };
  const cells = [slug];
  for (const [engine, title] of Object.entries(engines)) {
    const prefix = `[quality ${caseIndex + 1}/${inputs.length}] ${slug} | ${title}`;
    if (engine === "pele" && input.edges.some(e => e.source === e.target)) {
      // Pele draws self-loops in its renderer, outside its layout API.
      progress(`${prefix} | skipped (self-loops)`);
      cells.push("N/A");
      results.push({ name, engine });
      record[engine] = null;
      continue;
    }
    progress(prefix);
    const layout = engine === "pele" ? runPele(input, 1).layout
      : JSON.parse(execFileSync(worker, [engine, "1"], {input: JSON.stringify(input)})).layout;
    const graph = record[engine] = numeric(name, input, layout);
    if (graph.groups.length) graph.colors = groupColors(graph.groups, labels);
    const stats = metrics(graph);
    results.push({ name, engine, stats, alignment: alignment(graph, stats) });
    graph.bends = stats.bends;
    const file = `${engine}/${slug}.svg`;
    writeFileSync(join(out, file), render(layout, `${title} · ${slug}`));
    cells.push(`![${title}](${file})`);
  }
  index.push(`| ${cells.join(" | ")} |`);
  progress(`[quality ${caseIndex + 1}/${inputs.length}] ${slug} | completed`);
}
// Unsupported cases have a row but never contribute zeroes to a comparison.
function writeTable(filename, key) {
  const fields = Object.keys(results[0][key]);
  const rows = results.map(row =>
    [row.name, cases[row.name], row.engine, ...fields.map(k => row[key]?.[k] ?? "N/A")].join(","));
  const header = ["case", "input", "engine", ...fields].join(",");
  writeFileSync(join(out, filename), [header, ...rows].join("\n") + "\n");
}

writeTable("quality.csv", "stats");
writeTable("alignment.csv", "alignment");
writeFileSync(join(out, "comparison.md"), index.join("\n") + "\n");
if (process.argv[5]) writeFileSync(process.argv[5], JSON.stringify(comparisons));
