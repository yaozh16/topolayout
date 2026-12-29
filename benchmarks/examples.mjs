// Run one or more JSON examples in a chosen engine. Render only the final result.
import { execFileSync } from "node:child_process";
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { render } from "../scripts/gallery/render.mjs";

const root = fileURLToPath(new URL("../", import.meta.url));
const {values, positionals} = parseArgs({
  allowPositionals: true,
  options: {
    engine: {type: "string", multiple: true, default: ["topolayout"]},
    repeat: {type: "string", default: "1"},
    pele: {type: "string", default: join(root, "local/pele")},
  },
});
const repeat = Number(BigInt(values.repeat));
const inputs = positionals.length ? positionals : readdirSync(join(root, "examples/input-json"))
  .filter(f => f.endsWith(".json")).sort().map(f => join(root, "examples/input-json", f));

// Build the Rust runner once for the requested engines.
function buildRust() {
  const messages = execFileSync("cargo", [
    ...(values.engine.includes("shoal") ? ["+stable"] : []),
    "build", "--release", "--locked", "--bin", "layout-example", "--no-default-features",
    ...(values.engine.includes("shoal") ? ["--features", "shoal-groups"] : []),
    "--message-format=json-render-diagnostics",
  ], {cwd: join(root, "benchmarks"), encoding: "utf8", stdio: ["ignore", "pipe", "inherit"]});
  return messages.trim().split("\n").map(line => JSON.parse(line))
    .find(m => m.executable && m.target.name === "layout-example").executable;
}

const engines = new Map();
let worker;
for (const engine of values.engine) {
  if (engine === "pele") {
    const {loadPele} = await import("./engines/pele.mjs");
    engines.set(engine, await loadPele(values.pele));
  } else {
    worker ??= buildRust();
    engines.set(engine, (input, count) =>
      JSON.parse(execFileSync(worker, [engine, String(count)], {input: JSON.stringify(input)})));
  }
}

function unsupported(engine, input) {
  if (engine === "topolayout") return;
  if (input.view) return "logical views";
  if (input.constraints?.length || input.edges?.some(e => e.from_port || e.to_port || e.from || e.to)) {
    return "constraints or fixed ports";
  }
  if (input.options?.columns || input.options?.routing === "straight") return "grid or straight routing";
  if (engine === "pele" && input.options?.bundling === "auto") return "automatic bundling";
  if (engine === "pele" && input.edges?.some(e => e.source === e.target)) return "self-loops";
}

console.log("case,engine,iterations,total_ns,mean_ns,svg");
for (const file of inputs) {
  const name = basename(file, ".json").replace(/^\d+-/, "");
  const input = JSON.parse(readFileSync(file, "utf8"));
  // Use the shared routing settings for comparisons while keeping explicit input options.
  if (engines.size > 1 && engines.has("pele")) {
    input.options = {bundling: "off", port_spacing: 16, ...input.options};
  }
  for (const [engine, run] of engines) {
    const reason = unsupported(engine, input);
    if (reason) {
      console.error(`Skipping ${name} in ${engine} (unsupported ${reason})`);
      continue;
    }
    const {layout, elapsedNs} = run(input, repeat);
    const dir = join("target", "layouts", engine);
    mkdirSync(join(root, dir), {recursive: true});
    const svg = join(dir, name + ".svg");
    writeFileSync(join(root, svg), render(layout, `${engine} · ${name}`));
    console.log([name, engine, repeat, elapsedNs, Math.round(elapsedNs / repeat), svg].join(","));
  }
}
