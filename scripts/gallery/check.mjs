// Compare native Rust examples with the JSON adapter and the CLI in the same build.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { root } from "../codegen/examples.mjs";

function build(...args) {
  const messages = execFileSync("cargo", [
    "build", "--locked", "--release", "-p", "topolayout", ...args,
    "--message-format=json-render-diagnostics",
  ], { cwd: root, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] });
  return messages.trim().split("\n").map(line => JSON.parse(line))
    .filter(message => message.reason === "compiler-artifact");
}

export function buildTools(work) {
  const targets = build("--features", "render", "--examples");
  const examples = new Map(targets.filter(t => t.executable).map(t => [t.target.name, t.executable]));
  const tools = build("--features", "cli", "--bin", "topolayout", "--lib");
  const cli = tools.find(t => t.target.name === "topolayout" && t.executable).executable;
  const library = tools.find(t => t.target.name === "topolayout" && t.target.kind.includes("lib"));
  const rlib = library.filenames.find(file => file.endsWith(".rlib"));

  // Print the same Rust types as the examples, including the complete origin
  // maps. The CLI JSON format omits some of the internal layout fields.
  const reference = join(work, "reference");
  execFileSync("rustc", [
    "--edition=2024", "--extern", `topolayout=${rlib}`, "-L", `dependency=${join(dirname(rlib), "deps")}`,
    "-o", reference, "-",
  ], { cwd: root, input: `
    fn main() {
        let input = std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap();
        let request = topolayout::json::PreparedRequest::parse(&input).unwrap();
        let drawing = request.layout().unwrap();
        if let Some(view) = drawing.view() {
            println!("{view:#?}");
        } else {
            println!("{:#?}", drawing.geometry());
        }
    }` });
  return { cli, examples, reference };
}

export function check(tools, entry, work, svg) {
  const { input, layout, draw, output } = entry;
  const geometry = execFileSync(tools.examples.get(layout), [], { cwd: work });
  const expected = execFileSync(tools.reference, [input], { cwd: root });
  if (!geometry.equals(expected)) throw new Error(`Layout mismatch between ${layout} and ${input}`);
  execFileSync(tools.examples.get(draw), [], { cwd: work });
  if (!readFileSync(join(work, output)).equals(svg)) {
    throw new Error(`SVG mismatch between ${draw} and ${input}`);
  }
}
