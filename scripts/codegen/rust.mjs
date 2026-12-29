// Rust literals and repeated SDK calls shared by layout and drawing examples.
export function str(value) {
  // Rust uses braced Unicode escapes instead of JSON's four-digit escapes.
  return '"' + value.replace(/["\\\p{Cc}\p{Cf}]/gu, c => ({
    "\n": "\\n", "\r": "\\r", "\t": "\\t", '"': '\\"', "\\": "\\\\",
  })[c] ?? `\\u{${c.codePointAt(0).toString(16)}}`) + '"';
}

export function number(value) {
  if (!Number.isFinite(value)) throw new Error(`Expected a number, got ${value}`);
  return /[.e]/.test(String(value)) ? String(value) : `${value}.0`;
}

export function integer(value) {
  if (!Number.isSafeInteger(value) || value < 0) throw new Error(`Expected an index, got ${value}`);
  return String(value);
}

export function variant(value) {
  if (!/^[a-z][a-z0-9_]*$/.test(value)) throw new Error(`Unsupported variant ${value}`);
  return value.split("_").map(word => word[0].toUpperCase() + word.slice(1)).join("");
}

// Refuse to silently drop new fields when the JSON contract grows.
export function fields(object, supported) {
  const names = supported.split(" ");
  for (const key of Object.keys(object)) {
    if (!names.includes(key)) throw new Error(`Unsupported field ${key}`);
  }
}

export function array(values) {
  return `[${values.join(", ")}]`;
}

// Only coalesce adjacent, identical operations. Input order determines IDs.
export function calls(rows, names) {
  const bodies = rows.map(row => row.emit(names));
  const results = [];
  for (let i = 0; i < rows.length;) {
    let end = i + 1;
    while (end < rows.length && bodies[end] === bodies[i]) end++;
    if (end - i < 3) {
      for (; i < end; i++) results.push(rows[i].emit(rows[i].args));
    } else {
      const vars = names.slice(0, rows[i].args.length);
      const pattern = vars.length === 1 ? vars[0] : `(${vars.join(", ")})`;
      const tuples = rows.slice(i, end).map(row =>
        row.args.length === 1 ? row.args[0] : `(${row.args.join(", ")})`);
      results.push(`for ${pattern} in ${array(tuples)} { ${bodies[i]} }`);
      i = end;
    }
  }
  return results.join("\n");
}

// Derive imports from type references outside quoted user data.
export function program(header, body) {
  const source = body.join("\n\n");
  const code = source.replace(/"(?:\\.|[^"\\])*"/g, "");
  const types = [...new Set([...code.matchAll(/\b([A-Z]\w*)(?=::| \{)/g)].map(m => m[1]))].filter(name => name !== "Vec");
  const render = new Set(["Diagram", "Icon", "IconPosition", "Styles", "Svg"]);
  const imports = (path, names) => {
    if (!names.length) return "";
    const list = names.length === 1 ? names[0] : `{${names.sort().join(", ")}}`;
    return `use topolayout${path}::${list};\n`;
  };
  return `${header}
${imports("", types.filter(name => !render.has(name)))}${imports("::render", types.filter(name => render.has(name)))}
fn main() -> Result<(), Box<dyn std::error::Error>> {
${source}
Ok(())
}
`;
}
