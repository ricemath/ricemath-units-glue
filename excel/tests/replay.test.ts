import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/units-glue.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixture, numbers, Reader, results } from "./lib/fixtures.ts";
const transcript = results();
const path = process.env.RICEMATH_UNITS_GLUE_WASM;
assert.ok(path, "RICEMATH_UNITS_GLUE_WASM must name the wasm module");
const loaded = await load(readFileSync(path));
setEngine(loaded);
const source = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
const exports: Record<string, unknown> = functions;
// A member that gives a record of several results has no cell function; the single functions that it joins are here.
const unavailable: Record<string, string> = {
  factorValueF32: "The worksheet functions use double precision numbers.",
  convertF32: "The worksheet functions use double precision numbers.",
  convertTextF32: "The worksheet functions use double precision numbers.",
  convertTableF32:
    "The worksheet functions use double precision numbers and have no table result cell.",
  convertRatio: "Office.js cells cannot carry bigint ratio parts.",
  convertTextRatio: "Office.js cells cannot carry bigint ratio parts.",
  convertI64: "Office.js cells cannot carry signed 64-bit bigint values.",
  convertTextI64: "Office.js cells cannot carry signed 64-bit bigint values.",
  convertTable:
    "It gives a record of several results; the single functions that it joins are in this language.",
};
await test("Given f64 members, when binding coverage is checked, then every member has one custom function", (): void => {
  for (const member of Object.keys(loaded.f64).filter(
    (name): boolean => name !== "call" && !(name in unavailable),
  )) {
    const name = member.replace(/[A-Z]/g, (letter): string => `_${letter.toLowerCase()}`);
    assert.equal(typeof exports[name], "function", `missing custom function for ${member}`);
    assert.equal(source.split(`@customfunction ${name.toUpperCase()}\n`).length, 2, member);
  }
});
function inputs(name: string, r: Reader): unknown[] {
  const codecs =
    "product:uu quotient:uu conversion:uu power:un root:un factor_value:u symbol_of:u convert:nuu convert_exact:ruu format_base:dn convert_text:nlt arguments:llt find_argument:lllt check_argument:au"
      .split(" ")
      .find((pair): boolean => pair.startsWith(`${name}:`))
      ?.split(":")[1];
  return Array.from(codecs ?? "t", (c): unknown => {
    if (c === "u") return r.unit();
    if (c === "n") return r.number();
    if (c === "l") return r.lp();
    if (c === "r") return r.rational().flat().join("/");
    if (c === "d") return [Array.from({ length: 7 }, (): number => r.number())];
    if (c === "a") return [["", "", "", "", "", "", 0, ...r.unit().flat()]];
    return r.text();
  });
}
function expected(name: string, r: Reader): unknown {
  if ("product quotient power root find_unit parse_unit".split(" ").includes(name)) return r.unit();
  if (["conversion", "check_argument"].includes(name)) return r.conversion();
  if (["factor_value", "convert", "convert_text"].includes(name)) return r.number();
  if (name === "convert_exact") return r.rational();
  if (name === "find_argument") return r.argument();
  if (name === "arguments")
    return Array.from({ length: r.number() }, (): string[] => [
      JSON.stringify(r.argument().flat()),
    ]);
  if (name !== "find_prefix") return r.text();
  const exponent = r.number(),
    symbol = r.lp();
  return [[symbol, r.text(), exponent]];
}
function normalize(value: unknown): unknown {
  if (typeof value === "number") return bits(value);
  if (Array.isArray(value)) return value.map(normalize);
  return value;
}
await test("Given native results, when custom functions replay them, then all f64 bits and mapped errors agree", (): void => {
  const counts = new Map<string, number>(),
    pending = new Map<string, number>();
  let replayed = 0;
  for (const columns of transcript) {
    const [, type = "", index = "", caseNumber = "", args = "", out = "", status = ""] = columns;
    counts.set(type, (counts.get(type) ?? 0) + 1);
    assert.equal(Number(caseNumber), counts.get(type));
    const values = numbers(out);
    if (type === "f32") continue;
    const name = loaded.functionNames[Number(index)];
    assert.ok(name, `unknown member ${index}`);
    const fn = exports[name];
    if (typeof fn !== "function") {
      pending.set(name, (pending.get(name) ?? 0) + 1);
      continue;
    }
    const invoke = (): unknown =>
      Reflect.apply(fn, undefined, inputs(name, new Reader(numbers(args))));
    const label = `${type} ${name} ${caseNumber}`;
    if (Number(status)) {
      const kind = Number(status) & 255;
      assert.throws(invoke, kind === 1 || kind === 7 ? /#NUM!/ : /#VALUE!/, label);
    } else {
      assert.deepEqual(normalize(invoke()), normalize(expected(name, new Reader(values))), label);
    }
    replayed++;
  }
  for (const [i, type] of ["exact", "f64", "f32"].entries()) {
    const file = ["exact.tsv", "values.tsv", "values_f32.tsv"][i];
    assert.ok(file);
    assert.equal(fixture(file).length, [708, 1478, 1476][i]);
    assert.equal(counts.get(type), fixture(file).length);
  }
  console.log(`Excel replay: ${String(replayed)} lines; unbound: ${JSON.stringify([...pending])}`);
  assert.equal(pending.size, 0, "unbound transcript members");
  assert.equal(replayed, 2186);
});
await test("Given invalid Excel integers, when bound, then NUM is returned before wasm", (): void => {
  for (const value of ["bad", "1/0/2", "170141183460469231731687303715884105728/1"]) {
    assert.throws((): unknown => functions.convert_exact(value, "m", "m"), /#NUM!/);
  }
});
