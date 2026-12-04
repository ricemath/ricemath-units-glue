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
function binding(member: string): string {
  return member.replace(/[A-Z]/g, (letter): string => `_${letter.toLowerCase()}`);
}
await test("Given f64 members, when binding coverage is checked, then every member has one custom function", (): void => {
  for (const member of Object.keys(loaded.f64).filter((name): boolean => name !== "call")) {
    const name = binding(member);
    assert.equal(typeof exports[name], "function", `missing custom function for ${member}`);
    assert.equal(source.split(`@customfunction ${name.toUpperCase()}\n`).length, 2, member);
  }
});
function inputs(name: string, r: Reader): unknown[] {
  switch (name) {
    case "product":
    case "quotient":
    case "conversion":
      return [r.unit(), r.unit()];
    case "power":
    case "root":
      return [r.unit(), r.number()];
    case "factor_value":
    case "symbol_of":
      return [r.unit()];
    case "convert":
      return [r.number(), r.unit(), r.unit()];
    case "convert_exact":
      return [r.rational().flat().join("/"), r.unit(), r.unit()];
    case "format_base":
      return [Array.from({ length: 7 }, (): number[] => [r.number()]), r.number()];
    case "convert_text":
      return [r.number(), r.lp(), r.text()];
    case "arguments":
      return [r.lp(), r.lp(), r.text()];
    case "find_argument":
      return [r.lp(), r.lp(), r.lp(), r.text()];
    case "check_argument":
      return [[["", "", "", "", "", "", 0, ...r.unit().flat()]], r.unit()];
    default:
      return [r.text()];
  }
}
function expected(name: string, r: Reader): unknown {
  switch (name) {
    case "product":
    case "quotient":
    case "power":
    case "root":
    case "find_unit":
    case "parse_unit":
      return r.unit();
    case "conversion":
    case "check_argument":
      return r.conversion();
    case "convert_exact":
      return r.rational();
    case "find_prefix": {
      const exponent = r.number(),
        symbol = r.lp();
      return [[symbol, r.text(), exponent]];
    }
    case "find_argument":
      return r.argument();
    case "arguments":
      return Array.from({ length: r.number() }, (): string[] => [
        JSON.stringify(r.argument().flat()),
      ]);
    case "factor_value":
    case "convert":
    case "convert_text":
      return r.number();
    default:
      return r.text();
  }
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
  for (const [type, file, count] of [
    ["exact", "exact.tsv", 708],
    ["f64", "values.tsv", 1478],
    ["f32", "values_f32.tsv", 1476],
  ] as const) {
    assert.equal(fixture(file).length, count);
    assert.equal(counts.get(type), count);
  }
  console.log(`Excel replay: ${String(replayed)} lines; unbound: ${JSON.stringify([...pending])}`);
  assert.equal(pending.size, 0, "unbound transcript members");
  assert.equal(replayed, 2186);
});
