import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/units-glue.js";
import { setEngine } from "../src/engine.ts";
import { convert_text, convert_text_u } from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";
const wasm = process.env.RICEMATH_UNITS_GLUE_WASM;
assert.ok(wasm, "RICEMATH_UNITS_GLUE_WASM must name the wasm module");
setEngine(await load(readFileSync(wasm)));
const view = new DataView(new ArrayBuffer(8));
function number(hex: string): number {
  view.setBigUint64(0, BigInt(`0x${hex}`), true);
  return view.getFloat64(0, true);
}
function measuredRows(): string[][] {
  const path = process.env.RICEMATH_UNITS_GLUE_MEASURED;
  assert.ok(path, "RICEMATH_UNITS_GLUE_MEASURED must name the Rust measured rows");
  const lines = readFileSync(path, "utf8").trimEnd().split("\n");
  assert.equal(lines.pop(), `END ${String(lines.length)}`);
  assert.ok(lines.length > 1000);
  return lines.map((line): string[] => line.split("\t"));
}
await test("Given the Rust rows, when CONVERT_TEXT_U runs, then value and std_dev have equal bits", (): void => {
  for (const c of measuredRows()) {
    const [, from = "", to = "", value = "", dev = "", status = "", outValue, outDev] = c;
    const run = (): (number | string)[][] => convert_text_u(number(value), number(dev), from, to);
    if (status === "ok") {
      const [row] = run();
      assert.ok(row);
      assert.deepEqual([bits(Number(row[0])), bits(Number(row[1]))], [outValue, outDev]);
    } else {
      assert.throws(run, /#NUM!.*std_dev/);
    }
  }
});
await test("Given std_dev 0, when CONVERT_TEXT_U runs, then the value has the plain bits and std_dev is 0", (): void => {
  const [row] = convert_text_u(68, 0, "degF", "degC");
  assert.ok(row);
  assert.equal(bits(Number(row[0])), bits(convert_text(68, "degF", "degC")));
  assert.equal(row[1], 0);
});
await test("Given a temperature conversion, when CONVERT_TEXT_U runs, then std_dev takes the factor and no offset", (): void => {
  const [row] = convert_text_u(68, 1.8, "degF", "degC");
  assert.ok(row);
  assert.ok(Math.abs(Number(row[0]) - 20) < 1e-12);
  assert.ok(Math.abs(Number(row[1]) - 1) < 1e-12);
  const [kelvin] = convert_text_u(25, 0.3, "degC", "K");
  assert.ok(kelvin);
  assert.ok(Math.abs(Number(kelvin[1]) - 0.3) < 1e-12);
});
await test("Given a negative, infinite or NaN std_dev, when CONVERT_TEXT_U runs, then the error names std_dev", (): void => {
  for (const bad of [-1, Infinity, -Infinity, NaN]) {
    assert.throws((): unknown => convert_text_u(1, bad, "m", "km"), /#NUM!.*std_dev/);
  }
});
