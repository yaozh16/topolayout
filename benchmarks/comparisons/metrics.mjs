// Measure orthogonal polylines in layout coordinates, before SVG decoration.
const snap = n => Math.round(n * 1e6) / 1e6;
const inside = (v, a, b) => a < v && v < b;
const overlap = (l, r, a, b) => Math.max(0, Math.min(r, b) - Math.max(l, a));

// Extra waypoints on a straight run must not hide a crossing or split a node hit.
function segments(points) {
  const lines = [];
  for (let i = 2; i < points.length; i += 2) {
    const x = points[i - 2], y = points[i - 1], u = points[i], v = points[i + 1];
    if (x === u && y === v) continue;
    if (x !== u && y !== v) throw Error("Expected orthogonal routes");
    const horizontal = y === v;
    const start = horizontal ? x : y, end = horizontal ? u : v;
    const prev = lines.at(-1);
    if (prev && prev.horizontal === horizontal && prev.forward === (start < end)) {
      prev.lo = Math.min(prev.lo, end);
      prev.hi = Math.max(prev.hi, end);
    } else {
      lines.push({ horizontal, fixed: horizontal ? y : x, forward: start < end,
        lo: Math.min(start, end), hi: Math.max(start, end) });
    }
  }
  return lines;
}

export function metrics(graph) {
  const nodes = graph.nodes.map(([x, y, w, h]) => [x, y, x+w, y+h].map(snap));
  const jumps = new Set((graph.jumps ?? []).map(j => [j.edge, ...j.center.map(snap)].join()));
  let collisions = 0, hits = 0, crossings = 0, marked = 0, common = 0, bends = 0, length = 0;
  nodes.forEach(([x, y, right, bottom], i) => {
    for (const [a, b, c, d] of nodes.slice(0, i)) {
      if (overlap(x, right, a, c) && overlap(y, bottom, b, d)) collisions++;
    }
  });

  const previous = [];
  graph.edges.forEach(([source, target, ...points], id) => {
    const lines = segments(points.map(snap));
    const pierced = new Set();
    for (const [i, line] of lines.entries()) {
      const { horizontal, fixed, lo, hi } = line;
      length += hi - lo;
      if (i && lines[i-1].horizontal !== horizontal) bends++;
      nodes.forEach(([x, y, right, bottom], node) => {
        if (node === source || node === target) return;
        if (horizontal ? inside(fixed, y, bottom) && overlap(lo, hi, x, right)
                       : inside(fixed, x, right) && overlap(lo, hi, y, bottom)) pierced.add(node);
      });
      // Count each distinct pair of edges once per intersection. Jumps only
      // mark crossings on the two participating edges at this point.
      for (const other of previous) {
        if (horizontal === other.horizontal) {
          if (fixed === other.fixed) common += overlap(lo, hi, other.lo, other.hi);
        } else if (inside(fixed, other.lo, other.hi) && inside(other.fixed, lo, hi)) {
          crossings++;
          const xy = horizontal ? [other.fixed, fixed] : [fixed, other.fixed];
          if (jumps.has([id, ...xy].join()) || jumps.has([other.id, ...xy].join())) marked++;
        }
      }
    }
    hits += pierced.size;
    for (const line of lines) previous.push({ ...line, id });
  });
  return { node_overlaps: collisions, through_nodes: hits, crossings, marked_crossings: marked,
    overlap_length: +common.toFixed(2), bends, length: +length.toFixed(2),
    area: +(graph.width * graph.height).toFixed(2) };
}

// Compare adjacent rows across the current engine outputs using node centers.
export function alignment(graph, stats) {
  const rows = [...new Set(graph.nodes.map(n => snap(n[1])))].sort((a, b) => a - b);
  const rank = graph.nodes.map(n => rows.indexOf(snap(n[1])));
  const centers = graph.nodes.map(([x, , w]) => snap(x + w/2));
  const children = graph.nodes.map(() => []);
  let adjacent = 0, aligned = 0, longBends = 0;
  for (const [a, b, ...points] of graph.edges) {
    const delta = rank[b] - rank[a];
    if (delta === 1) children[a].push(centers[b]);
    if (Math.abs(delta) === 1) {
      adjacent++;
      if (centers[a] === centers[b]) aligned++;
    } else if (Math.abs(delta) > 1) {
      const lines = segments(points.map(snap));
      longBends += lines.filter((line, i) => i && line.horizontal !== lines[i-1].horizontal).length;
    }
  }
  // A parent with children on the next row can be measured against their span.
  const errors = children.flatMap((xs, i) =>
    xs.length ? [Math.abs(centers[i] - (Math.min(...xs) + Math.max(...xs))/2)] : []);
  return {
    width: +graph.width.toFixed(2), height: +graph.height.toFixed(2),
    center_error: errors.length ? snap(Math.max(...errors)) : "N/A",
    aligned_adjacent: aligned, adjacent, long_edge_bends: longBends,
    crossings: stats.crossings, bends: stats.bends, length: stats.length,
    decorations: graph.jumps?.length ?? 0,
  };
}
