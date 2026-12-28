// Generate the gallery and check the Rust examples against the same CLI exports.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { render } from "./render.mjs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const root = new URL("../../", import.meta.url);
const docs = new URL("docs/", root);
const output = new URL("examples/output-svg/", root);
const index = new URL("gallery.md", docs);

// Keep the input extension in each key so JSON and PUML can share a basename.
const captions = new Map([
  ["services.json", ["Applications", "Service dependencies", "Follow two requests across the API and worker paths from Gateway to Store."]],
  ["tree.json", ["Graph shapes", "Tree", "Each parent sits over the midpoint of its children."]],
  ["diamond.json", ["Graph shapes", "Diamond", "Two branches split at A and join at D."]],
  ["chain.json", ["Graph shapes", "Chain", "Four nodes share a vertical centerline."]],
  ["fan-out.json", ["Routing", "Fan-out", "Five outgoing edges share a trunk below A."]],
  ["fan-in.json", ["Routing", "Fan-in", "Five incoming paths converge above F."]],
  ["dag.json", ["Graph shapes", "Directed acyclic graph", "A node can receive connections from multiple branches."]],
  ["long-edges.json", ["Routing", "Long edges", "Edges that skip layers go around the central chain."]],
  ["cycle.json", ["Edge patterns", "Cycle", "Return paths run beside the main chain."]],
  ["self-loops.json", ["Edge patterns", "Self-loops", "Each loop returns to a separate contact on its own node."]],
  ["parallel.json", ["Edge patterns", "Parallel edges", "Several edges connect the same pair of nodes through separate ports."]],
  ["bidirectional.json", ["Edge patterns", "Bidirectional edges", "Separate arrowheads show the two directions between neighbors."]],
  ["disconnected.json", ["Nodes and components", "Disconnected components", "A tree, a cycle and isolated nodes share a canvas."]],
  ["mixed-sizes.json", ["Nodes and components", "Mixed sizes", "Nodes retain their input widths and heights."]],
  ["crossings.json", ["Routing", "Line jumps", "Arcs distinguish crossings from connections in three dense layers."]],
  ["hardware.json", ["Hardware", "Hardware groups", "Two NUMA domains face each other across a pair of reciprocal NPU links."]],
  ["numa.json", ["Hardware", "Nested NUMA domains", "The layout aligns both NUMA domains automatically. One fixed port sets where the link leaves npu0."]],
  ["memberships.json", ["Logical views", "Overlapping memberships", "Dashed regions show two logical sets. Both domains use one memory node."]],
  ["aggregate.json", ["Logical views", "Aggregation", "Both sides start with the same graph. Only the right side [combines nodes and collapses the worker group](interface.md#aggregation-and-collapse)."]],
  ["channels.json", ["Applications", "Communication channels", "A sender connects to 44 channels. Each channel has a two-way link to its owner."]],
  ["single.json", ["Nodes and components", "Single node", "The canvas contains one node and no routes."]],
  ["empty.json", ["Nodes and components", "Empty graph", "The CLI returns a zero-size canvas. The label below marks the empty result."]],
  ["gpu-server.json", ["Applications", "Multi-GPU server",
    "The two network adapters face each other across separate links. The input specifies group membership and spacing without fixing any coordinates or ports.",
    { example: "draw_gpu_server", layout: "gpu_server", output: "gpu-server.svg" }]],
  ["pipeline.json", ["Applications", "Deployment pipeline",
    "The orange retry path runs from Canary back to Build. Arcs distinguish crossings from branches.",
    { example: "draw_pipeline", layout: "pipeline", output: "pipeline.svg" }]],
  ["worker-pools.json", ["Applications", "Worker pools",
    "One diagram places two groups side by side. The left group shows all 12 workers. The right group combines them into three pools with `show_members` enabled. Each of its six paths maps back to four [original edges](interface.md#original-id-lookup).",
    { example: "draw_worker_pools", layout: "worker_pools", output: "worker-pools.svg" }]],
  ["styled.json", ["Applications", "Built-in icons",
    "The CPU and both GPUs use [built-in icons](guide.md#built-in-icons).",
    { example: "styled", output: "hardware.svg" }]],
  ["member-detail.json", ["Logical views", "Member detail",
    "Pool A and the collapsed Storage group use [`show_members`](interface.md#aggregation-and-collapse) to display their original nodes. Pool B keeps the default compact label. All three retain a single set of external connections.",
    { output: "member-detail.svg" }]],
  ["system-context.puml", ["C4 overview (PUML)", "System context", "The CLI, Rust SDK and C API serve different callers."]],
  ["containers.puml", ["C4 overview (PUML)", "Gallery containers", "The Node.js generator builds the CLI with Cargo and runs it on each example."]],
  ["cli-components.puml", ["C4 components (PUML)", "CLI modules", "The CLI parses input, requests a layout and renders the result."]],
  ["layout-components.puml", ["C4 components (PUML)", "Layout engine", "The engine assigns layers, routes edges and places labels."]],
  ["topolayout-crates.puml", ["C4 components (PUML)", "Crate dependencies", "The CLI and C library share the JSON adapter and the Rust layout engine."]],
]);

function buildTools() {
  // Cargo reports the executable path even with a custom target directory.
  const messages = execFileSync("cargo", [
    "build", "--locked", "--release", "-p", "topolayout-cli", "-p", "topolayout-render",
    "--bin", "topolayout", "--examples", "--message-format=json-render-diagnostics",
  ], { cwd: root, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] });
  return new Map(messages.trim().split("\n").map(line => JSON.parse(line))
    .filter(message => message.executable).map(message => [message.target.name, message.executable]));
}

function examples(format) {
  const dir = `examples/input-${format}/`;
  const files = readdirSync(new URL(dir, root)).filter(file => file.endsWith(`.${format}`));
  return files.sort().map(file => {
    const key = file.replace(/^\d+-/, "");
    const [category, title, caption, showcase] = captions.get(key) ?? [
      `Other ${format.toUpperCase()} examples`, file, "",
    ];
    return { category, title, caption, showcase, format, input: dir + file, svg: file + ".svg" };
  });
}

function draw(tools, { format, input, svg, title, showcase }, work) {
  const run = (...args) => execFileSync(tools.get("topolayout"), ["layout", input, ...args], { cwd: root });
  const request = format === "json" && JSON.parse(readFileSync(new URL(input, root), "utf8"));
  // Geometry-only examples retain the gallery theme.
  const detail = request.view?.aggregates?.some(item => item.show_members)
    || request.view?.collapsed_groups?.some(item => item.show_members);
  const drawing = format === "puml" || showcase?.example || request.style || detail
    ? run("--format", "svg")
    : render(JSON.parse(run()), title);
  if (showcase?.example) {
    execFileSync(tools.get(showcase.example), [], { cwd: work });
    const rust = readFileSync(join(work, showcase.output));
    if (!rust.equals(drawing)) {
      throw new Error(`SVG mismatch between Rust example ${showcase.example} and ${input}`);
    }
  }
  writeFileSync(new URL(svg, output), drawing);
}

// Use the same renderer for the icon reference and the user's diagrams.
function drawIcons(cli, icons) {
  const names = Object.keys(icons);
  const request = {
    nodes: names.map(id => ({ id, width: 148, height: 44 })),
    style: names.map(icon => ({ nodes: [icon], icon })),
    options: { columns: 5, node_spacing: 14, rank_spacing: 14 },
  };
  const drawing = execFileSync(cli, ["layout", "--format", "svg"], { cwd: root, input: JSON.stringify(request) });
  writeFileSync(new URL("assets/icons.svg", docs), drawing);
}

function section({ title, caption, format, input, svg, showcase }) {
  const { example, layout } = showcase ?? {};
  const destination = showcase?.output ? ` -o ${showcase.output}` : "";
  return [
    `## ${title}`,
    caption,
    example && `[Draw the same SVG in Rust](../crates/topolayout-render/examples/${example}.rs) with \`cargo run --release -p topolayout-render --example ${example}\`.`,
    layout && `[Inspect the layout](../crates/topolayout/examples/${layout}.rs) with \`cargo run --release --example ${layout}\`.`,
    `[${format.toUpperCase()} input](../${input})`,
    `![${title}](../examples/output-svg/${svg})`,
    `\`\`\`sh\ncargo run --release -p topolayout-cli -- layout ${input}${destination}\n\`\`\``,
  ].filter(Boolean).join("\n\n");
}

function generate() {
  const tools = buildTools();
  const cli = tools.get("topolayout");
  const icons = JSON.parse(execFileSync(cli, ["icons"], { cwd: root, encoding: "utf8" }));
  const entries = [...examples("json"), ...examples("puml")];
  const assets = new URL("assets/", docs);
  mkdirSync(assets, { recursive: true });
  mkdirSync(output, { recursive: true });
  drawIcons(cli, icons);
  const work = mkdtempSync(join(tmpdir(), "topolayout-gallery-"));
  try {
    for (const entry of entries) draw(tools, entry, work);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }

  // Retire only drawings listed in the previous generated index.
  const live = new Set(entries.map(e => e.svg));
  const old = existsSync(index) ? readFileSync(index, "utf8") : "";
  const images = /!\[[^\]]*\]\(\.\.\/examples\/output-svg\/([\w.-]+\.(?:json|puml)\.svg)\)/g;
  for (const [, file] of old.matchAll(images)) {
    if (!live.has(file)) rmSync(new URL(file, output), { force: true });
  }

  const rows = [];
  for (const [category, items] of Map.groupBy(entries, e => e.category)) {
    const links = items.map(({ title }) => {
      const anchor = title.toLowerCase().replaceAll(".", "").replaceAll(" ", "-");
      return `[${title}](#${anchor})`;
    });
    rows.push(`| ${category} | ${links.join(", ")} |`);
  }
  writeFileSync(index, `# Layout gallery

| Category | Examples |
|---|---|
${rows.join("\n")}

Run each command from the repository root. Omit \`-o\` to get the geometry as JSON.
See the [rendering guide](guide.md#alignment-and-line-jumps) and [benchmarks](benchmarks.md).

${entries.map(section).join("\n\n")}

Regenerate this page and the SVGs with \`node scripts/gallery/generate.mjs\`.
`);
}

generate();
