// Geometry cases for the common layout measurements.
import assert from "node:assert/strict";
import test from "node:test";
import { alignment, metrics } from "./metrics.mjs";

test("a line jump marks a crossing without removing the geometric intersection", () => {
  const graph = { width: 10, height: 10, nodes: [],
    edges: [[0, 1, 0, 5, 5, 5, 10, 5], [2, 3, 5, 0, 5, 10]],
  };
  const plain = metrics(graph);
  assert.equal(plain.crossings, 1);
  assert.equal(plain.marked_crossings, 0);
  assert.equal(plain.bends, 0);
  assert.equal(plain.length, 20);
  assert.equal(plain.area, 100);
  const jumps = [{center: [5, 5], edge: 1}];
  assert.deepEqual(metrics({...graph, jumps}), {...plain, marked_crossings: 1});
  assert.deepEqual(metrics({...graph, jumps: [{center: [5, 5], edge: 2}]}), plain);
});

test("overlap uses length per pair and excludes endpoint contacts", () => {
  const graph = { width: 12, height: 8, nodes: [],
    edges: [[0, 1, 0, 2, 10, 2], [2, 3, 12, 2, 4, 2, 4, 8], [4, 5, 6, 2, 7, 2]],
  };
  const m = metrics(graph);
  assert.equal(m.overlap_length, 6 + 1 + 1);
  assert.equal(m.crossings, 0);
  assert.equal(m.bends, 1);
  assert.equal(m.length, 25);
});

test("a route touching a boundary is clear, a route piercing a node counts once", () => {
  const graph = { width: 24, height: 10,
    nodes: [[0, 0, 4, 4], [20, 0, 4, 4], [8, 2, 8, 8], [16, 6, 4, 4]],
    edges: [[0, 1, 2, 2, 22, 2]],
  };
  const clear = metrics(graph);
  assert.equal(clear.node_overlaps, 0);
  assert.equal(clear.through_nodes, 0);
  graph.nodes.push([14, 7, 4, 3]);
  graph.edges = [[0, 1, 2, 2, 10, 2, 10, 5, 16, 5, 16, 2, 22, 2]];
  const hit = metrics(graph);
  assert.equal(hit.node_overlaps, 2);
  assert.equal(hit.through_nodes, 1);
});

test("alignment uses current node centers and counts bends across skipped rows", () => {
  const graph = { width: 12, height: 12,
    nodes: [[4, 0, 4, 2], [0, 5, 2, 2], [10, 5, 2, 2], [0, 10, 2, 2]],
    edges: [[0, 1, 5, 2, 5, 3, 1, 3, 1, 5], [0, 2, 7, 2, 7, 3, 11, 3, 11, 5],
      [1, 3, 1, 7, 1, 10], [0, 3, 6, 2, 6, 8, 1, 8, 1, 10]],
  };
  const a = alignment(graph, metrics(graph));
  assert.equal(a.center_error, 0);
  assert.equal(a.adjacent, 3);
  assert.equal(a.aligned_adjacent, 1);
  assert.equal(a.long_edge_bends, 2);
  graph.nodes[0][0] += 2;
  assert.equal(alignment(graph, metrics(graph)).center_error, 2);
});
