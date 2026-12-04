import {
  readFileSync,
  readdirSync,
  mkdirSync,
  writeFileSync,
  copyFileSync,
  existsSync,
} from "node:fs";
import { dirname, resolve, join } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
const excel = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const root = dirname(excel);
const read = (path) => readFileSync(join(excel, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const shape = (type) => ({
  type: type.startsWith("number") ? "number" : type.startsWith("string") ? "string" : "any",
  dimensionality: type.includes("[][]") || type === "Row" ? "matrix" : "scalar",
});
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(excel, "src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const pattern =
      /\/\*\*([\s\S]*?)\*\/\s*(?:export\s+)?function\s+(\w+)\(([^)]*)\):\s*([^\s{]+)/g;
    for (const [, doc, name, args, result] of read(`src/${file}`).matchAll(pattern)) {
      const lines = doc.split("\n").map((line) => line.replace(/^\s*\* ?/, "").trim());
      const id = lines.find((line) => line.startsWith("@customfunction "))?.split(/\s+/)[1];
      if (!id) continue;
      const description = lines
        .slice(
          0,
          lines.findIndex((line) => line.startsWith("@")),
        )
        .join(" ")
        .trim();
      if (!description) fail(`${name}: missing description`);
      const parameters = args
        ? args.split(",").map((arg) => {
            const [parameter, type] = arg.trim().split(/:\s*/);
            const text = lines
              .find((line) => line.startsWith(`@param ${parameter} `))
              ?.slice(parameter.length + 8)
              .trim();
            if (!text) fail(`${name}: @param ${parameter} has no text`);
            return { name: parameter, description: text, ...shape(type) };
          })
        : [];
      if (functions.some((fn) => fn.id === id)) fail(`${name}: duplicate id ${id}`);
      functions.push({ id, name: id, description, parameters, result: shape(result) });
    }
  }
  return { functions };
}
function functionsJson(check) {
  const value = metadata();
  const expected = `${JSON.stringify(value, null, 2)}\n`;
  const path = "generated/functions.json";
  if (check) {
    const actual = read(path).split("\n");
    const lines = expected.split("\n");
    const index = lines.findIndex((line, i) => line !== actual[i]);
    if (index !== -1 || actual.length !== lines.length) {
      const line = index === -1 ? lines.length : index + 1;
      const id =
        [
          ...lines
            .slice(0, line)
            .join("\n")
            .matchAll(/"id": "([^"]+)"/g),
        ].at(-1)?.[1] ?? "metadata";
      fail(`${id}: ${path} differs at line ${line}`);
    }
  } else {
    mkdirSync(join(excel, "generated"), { recursive: true });
    writeFileSync(join(excel, path), expected);
  }
}
// Parse this manifest's XML subset without fetching DTDs or accepting entities.
function xml(text) {
  const stack = [],
    nodes = [];
  let roots = 0;
  const clean = text.replace(/<\?xml[^?]*\?>|<!--[\s\S]*?-->/g, (markup) => {
    if (markup.startsWith("<!--") && /--|-$/.test(markup.slice(4, -3)))
      fail("XML: malformed comment");
    return "";
  });
  if (clean.replace(/<[^>]*>/g, "").includes("]]>")) fail("XML: invalid text");
  let end = 0;
  for (const match of clean.matchAll(/<([^<>]+)>/g)) {
    if (clean.slice(end, match.index).includes("<")) fail("XML: malformed markup");
    if (!stack.length && clean.slice(end, match.index).trim()) fail("XML: text outside root");
    end = match.index + match[0].length;
    const tag = match[1];
    if (tag.startsWith("/")) {
      if (stack.pop() !== tag.slice(1)) fail("XML: mismatched closing tag");
      continue;
    }
    const name = tag.match(/^[\w:.-]+/)?.[0];
    if (!name) fail("XML: invalid element");
    const attrs = {},
      rest = tag.slice(name.length).replace(/\/$/, "");
    const remainder = rest.replace(
      /\s+([\w:.-]+)\s*=\s*(["'])([^<>]*?)\2/g,
      (_, key, quote, value) => {
        if (key in attrs) fail("XML: duplicate attribute");
        attrs[key] = value;
        return "";
      },
    );
    if (remainder.trim()) fail("XML: malformed attribute");
    if (!stack.length) roots++;
    nodes.push({ name, attrs });
    if (!tag.endsWith("/")) stack.push(name);
  }
  if (
    stack.length ||
    roots !== 1 ||
    clean.slice(end).trim() ||
    /&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(clean)
  )
    fail("XML: malformed document");
  return nodes;
}
const assets = {
  "excel/src/functions.html": "src/functions.html",
  "excel/src/register.js": "src/register.ts",
  "excel/generated/functions.json": "generated/functions.json",
};
function manifest() {
  const text = read("manifest.xml"),
    nodes = xml(text);
  if (!/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(text)) fail("Id must be a GUID");
  if (!text.includes(`<Version>${JSON.parse(read("package.json")).version}.0</Version>`))
    fail("Version differs from package.json");
  const ns = nodes.find((n) => n.name === "Namespace")?.attrs.resid;
  if (!ns || !nodes.some((n) => n.attrs.id === ns && n.attrs.DefaultValue === "UNITSGLUE"))
    fail("Wrong namespace");
  for (const node of nodes) {
    const url = node.attrs.DefaultValue;
    if (!url || (!node.name.endsWith("Url") && node.name !== "SourceLocation")) continue;
    const path = url.replace("https://localhost:3000/", "");
    if (!assets[path] || !existsSync(join(excel, assets[path]))) fail(`Missing resource: ${url}`);
  }
  for (const node of nodes.filter((n) => n.attrs.resid)) {
    if (!nodes.some((n) => n.attrs.id === node.attrs.resid))
      fail(`Missing resource: ${node.attrs.resid}`);
  }
}
function build(out) {
  manifest();
  functionsJson(true);
  execFileSync("tsc", ["-p", join(excel, "tsconfig.json"), "--rootDir", root, "--outDir", out], {
    stdio: "inherit",
  });
  const copy = (source, target) => {
    const dest = join(out, target);
    mkdirSync(dirname(dest), { recursive: true });
    copyFileSync(source, dest);
  };
  for (const [target, source] of Object.entries(assets)) {
    if (!target.endsWith(".js")) copy(join(excel, source), target);
  }
  copy(join(root, "wasm/js/units-glue.js"), "wasm/js/units-glue.js");
  copy(join(excel, "manifest.xml"), "manifest.xml");
  const wasm = ["target/wasm", "target/wasm32-unknown-unknown/release"]
    .map((dir) => join(root, dir, "ricemath_units_glue_wasm.wasm"))
    .find(existsSync);
  if (wasm) copy(wasm, "excel/src/ricemath_units_glue_wasm.wasm");
  else console.log("SKIPPED: WebAssembly module is not built");
}
try {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) manifest();
  else if (command === "build" && arg) build(resolve(arg));
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
