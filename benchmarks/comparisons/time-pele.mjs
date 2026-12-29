// Measure the same flat graph as the native workers, without timing input copies.
import { readFileSync } from "node:fs";
import { loadPele } from "../engines/pele.mjs";

const [source, warmups, samples] = process.argv.slice(2);
const run = await loadPele(source);
const { sizes, pairs } = JSON.parse(readFileSync(0, "utf8"));
const graph = {
  nodes: sizes.map(([width, height], id) => ({ id, width, height })),
  edges: pairs.map(([source, target]) => ({ source, target })),
  options: { port_spacing: 16 },
};
const times = [];
const { layout } = run(graph, Number(warmups) + Number(samples), ns => times.push(ns));
console.log(layout.edges.length);
console.log(times.slice(Number(warmups)).join(" "));
