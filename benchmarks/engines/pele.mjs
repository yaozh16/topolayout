// Prepare Pele directly from an example. No other engine's geometry enters the solver.
import { registerHooks } from "node:module";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

export async function loadPele(source) {
  const layeredUrl = pathToFileURL(resolve(source, "src/layout/layered.ts"));
  const compoundUrl = new URL("compound.ts", layeredUrl);
  const flat = await import(layeredUrl);
  // Resolve Pele's internal compiled import to the adjacent TypeScript file.
  const hook = registerHooks({
    resolve(specifier, context, next) {
      return next(context.parentURL === compoundUrl.href && specifier === "./layered.js"
        ? layeredUrl.href : specifier, context);
    },
  });
  try {
    const compound = await import(compoundUrl);
    return (input, repeat, sample) => run(flat, compound, input, repeat, sample);
  } finally {
    hook.deregister();
  }
}

function run(flat, compound, input, repeat, sample) {
  const { nodes, edges = [], groups = [], options = {} } = input;
  // The compound API also handles layouts whose direction is not top to bottom.
  const direction = options.direction ?? "TB";
  const nested = groups.length > 0 || direction !== "TB";
  const spacing = {
    nodeSep: options.node_spacing ?? 60, rankSep: options.rank_spacing ?? 72,
    edgeSep: options.edge_spacing ?? 16, portSep: options.port_spacing ?? (nested ? 16 : 20),
    tracks: true,
  };
  const ids = new Map([...nodes, ...groups].map((v, i) => [v.id, i]));
  const items = nodes.map((node, seq) => {
    const width = node.width ?? input.node_defaults?.width ?? 96;
    const height = node.height ?? input.node_defaults?.height ?? 40;
    return nested
      ? {...compound.cnode(width, height, ids.get(node.parent)), seq, span: width - 24}
      : {...flat.lnode(width, height), span: width - 24};
  });
  for (const group of groups) {
    const pad = spacing.edgeSep;
    items.push({...compound.cnode(0, 0, ids.get(group.parent)), isGroup: true,
      padX: pad, padTop: pad, padBottom: pad, span: Infinity});
  }
  const links = edges.map(({source, target}) => {
    const src = ids.get(source), dst = ids.get(target);
    return nested
      ? {src, dst, minlen: 1, labelW: 0, labelH: 0, route: [], labelX: 0, labelY: 0}
      : flat.ledge(src, dst);
  });

  // Both Pele entry points mutate their arguments. Restore them before each timer starts.
  let ns, es, size, elapsed = 0n;
  for (let i = 0; i < repeat; i++) {
    ns = structuredClone(items);
    es = structuredClone(links);
    const start = process.hrtime.bigint();
    size = nested ? compound.compoundLayout(ns, es, direction, spacing) : flat.layered(ns, es, spacing);
    const duration = process.hrtime.bigint() - start;
    elapsed += duration;
    sample?.(Number(duration));
  }
  const rect = ({id}, i) => {
    const {x, y, w, h} = ns[i];
    return {id, x: x - w/2, y: y - h/2, width: w, height: h};
  };
  const layout = {
    width: size.width, height: size.height,
    nodes: nodes.map(rect), groups: groups.map((g,i) => rect(g, nodes.length + i)),
    edges: edges.map(({source, target}, id) => {
      // Compound routes contain (x, y, axis) triples. Flat routes contain pairs.
      const xy = nested ? es[id].route.filter((_, i) => i % 3 !== 2) : es[id].points;
      const points = Array.from({length: xy.length / 2}, (_, i) => xy.slice(2*i, 2*i+2));
      return {id, source, target, points};
    }),
  };
  return {layout, elapsedNs: Number(elapsed)};
}
