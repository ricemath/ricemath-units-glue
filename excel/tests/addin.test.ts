import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { test } from "node:test";
const root = resolve(import.meta.dirname, "../..");
function run(command: string, cwd = root): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, ["excel/tools/addin.mjs", ...command.split(" ")], {
    cwd,
    encoding: "utf8",
  });
}
function changed(file: string, before: string, after: string, command: string): string {
  mkdirSync(join(root, "target"), { recursive: true });
  const cwd = mkdtempSync(join(root, "target/addin-test-"));
  try {
    cpSync(join(root, "excel"), join(cwd, "excel"), { recursive: true });
    const path = join(cwd, file);
    writeFileSync(path, readFileSync(path, "utf8").replace(before, after));
    const result = run(command, cwd);
    assert.notEqual(result.status, 0);
    return String(result.stderr);
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
}
await test("Given JSDoc, when checked, then metadata has exactly 17 matching registrations", (): void => {
  assert.equal(run("functions-json --check").status, 0);
  const metadata = JSON.parse(
    readFileSync(join(root, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string; parameters: { type: string; dimensionality: string }[] }[];
  };
  const register = readFileSync(join(root, "excel/src/register.ts"), "utf8");
  const ids = [...register.matchAll(/^  ([A-Z_]+): functions\./gm)].map((m) => m[1]);
  assert.equal(metadata.functions.length, 17);
  assert.deepEqual(ids.sort(), metadata.functions.map((f) => f.id).sort());
  const matrix = metadata.functions.find((f) => f.id === "FORMAT_BASE")?.parameters[0];
  assert.equal(matrix?.type, "number");
  assert.equal(matrix?.dimensionality, "matrix");
});
await test("Given changed param text, when checked, then the function and line are reported", (): void => {
  assert.match(
    changed(
      "excel/src/functions.ts",
      "@param a Linear",
      "@param a Changed",
      "functions-json --check",
    ),
    /PRODUCT.*line/,
  );
});
await test("Given missing documentation, when generated, then the function is reported", (): void => {
  for (const [before, after] of [
    ["Multiply two linear units.", ""],
    ["@param a Linear unit text or unit row; exponents i32, factor i128, pi in -4..4.", "@param a"],
  ]) {
    assert.match(
      changed("excel/src/functions.ts", before ?? "", after ?? "", "functions-json"),
      /product/i,
    );
  }
});
await test("Given manifest, when validated, then bad namespace, XML, and resources fail", (): void => {
  assert.equal(run("check-manifest").status, 0);
  for (const [before, after, expected] of [
    ["UNITSGLUE", "WRONG", "namespace"],
    ["excel/src/functions.html", "missing.html", "resource"],
    ["</Host>", "</Wrong>", "XML"],
    ["localhost is a sideload", "localhost -- is a sideload", "XML"],
    [">ricemath<", ">rice]]>math<", "XML"],
    ["0.1.0.0", "0.2.0.0", "Version"],
  ]) {
    assert.match(
      changed("excel/manifest.xml", before ?? "", after ?? "", "check-manifest"),
      new RegExp(expected ?? ""),
    );
  }
});
await test("Given tsc, when built, then the repository layout and browser resources exist", (): void => {
  const out = "target/excel/test-dist";
  const result = run(`build ${out}`);
  assert.equal(result.status, 0, String(result.stderr));
  if (process.env.RICEMATH_UNITS_GLUE_WASM)
    assert.deepEqual(
      readFileSync(join(root, out, "excel/src/ricemath_units_glue_wasm.wasm")),
      readFileSync(process.env.RICEMATH_UNITS_GLUE_WASM),
    );
  for (const file of [
    "excel/src/register.js",
    "excel/src/functions.js",
    "wasm/js/units-glue.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "manifest.xml",
  ]) {
    assert.ok(readFileSync(join(root, out, file)).length);
  }
});
await test(
  "Given Office readiness, when initialized, then every id uses the loaded engine",
  { skip: !process.env.RICEMATH_UNITS_GLUE_WASM },
  async (t): Promise<void> => {
    const wasm = process.env.RICEMATH_UNITS_GLUE_WASM;
    if (!wasm) return;
    let ready: (() => Promise<void>) | undefined;
    const associated = new Map<string, unknown>();
    Object.assign(globalThis, {
      Office: {
        onReady(callback: () => Promise<void>): void {
          ready = callback;
        },
      },
      CustomFunctions: {
        associate(id: string, fn: unknown): void {
          associated.set(id, fn);
        },
        Error,
        ErrorCode: { invalidNumber: "NUM", notAvailable: "NA", invalidValue: "VALUE" },
      },
    });
    t.mock.method(globalThis, "fetch", (input: unknown): Promise<Response> => {
      assert.match(String(input), /excel\/src\/ricemath_units_glue_wasm.wasm$/);
      return Promise.resolve(new Response(readFileSync(wasm)));
    });
    const { registrations } = await import("../src/register.ts");
    assert.equal(associated.size, 0);
    assert.ok(ready);
    await ready();
    assert.deepEqual(Object.fromEntries(associated), registrations);
    assert.equal(registrations.CONVERT_TEXT(1, "m", "cm"), 100);
    assert.throws((): unknown => registrations.ROOT("m", 0), /NUM/);
    assert.throws((): unknown => registrations.PARSE_UNIT("unknown"), /VALUE/);
  },
);
