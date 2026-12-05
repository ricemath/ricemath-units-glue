import { spawnSync } from "node:child_process";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, STATUS, UnitsGlueError } from "../../wasm/js/units-glue.js";
import type { Unit } from "../../wasm/js/units-glue.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { power, product, quotient, root } from "../src/functions.ts";

const path = process.env.RICEMATH_UNITS_GLUE_WASM;
assert.ok(path, "RICEMATH_UNITS_GLUE_WASM must name the wasm module");
const loaded = await load(await readFile(path));

function row(u: Unit): (number | string)[][] {
  return [
    [
      ...u.exponents,
      u.pi,
      String(u.factor_num),
      String(u.factor_den),
      String(u.offset_num),
      String(u.offset_den),
      u.value,
    ],
  ];
}

await test("Given no engine, when accessed, then initialization fails", (): void => {
  assert.throws(engine, /engine.*initialized/i);
  setEngine(loaded);
  assert.equal(engine(), loaded);
});

await test("Given linear units, when dispatched, then all fields equal f64 bits", (): void => {
  const a = loaded.f64.parseUnit("ft");
  const b = loaded.f64.parseUnit("s");
  assert.deepEqual(product("ft", "s"), row(loaded.f64.product(a, b)));
  assert.deepEqual(quotient("ft", "s"), row(loaded.f64.quotient(a, b)));
  for (const k of [-2, 0, 2]) {
    assert.deepEqual(power("ft", k), row(loaded.f64.power(a, k)));
  }
  assert.deepEqual(root("ft^2", 2), row(loaded.f64.root(loaded.f64.parseUnit("ft^2"), 2)));
  assert.deepEqual(
    power("1", -2147483648),
    row(loaded.f64.power(loaded.f64.parseUnit("1"), -2147483648)),
  );
  assert.deepEqual(
    root("1", 2147483647),
    row(loaded.f64.root(loaded.f64.parseUnit("1"), 2147483647)),
  );
  assert.ok(product("Qm", "1").flat().includes("1000000000000000000000000000000"));
});

await test("Given invalid inputs, when called, then NUM names the input", (): void => {
  assert.throws((): unknown => product("degC", "m"), /#NUM!.*a/);
  assert.throws((): unknown => quotient("m", "degF"), /#NUM!.*b/);
  for (const k of [NaN, Infinity, 0.5, -2147483649, 2147483648]) {
    assert.throws((): unknown => power("m", k), /#NUM!.*k/);
  }
  for (const n of [0, -1, NaN, Infinity, 1.5, 2147483648]) {
    assert.throws((): unknown => root("m", n), /#NUM!.*n/);
  }
  assert.throws((): unknown => root("m", 2), /#NUM!/);
  assert.throws((): unknown => product("unknown", "m"), /#VALUE!/);
});

await test("Given a factory, when wrapper errors occur, then codes and messages map", (): void => {
  setErrorFactory((code: string, message: string): Error => new Error(`${code}: ${message}`));
  for (const status of [STATUS.INVALID_INPUT, STATUS.NO_VALUE, STATUS.SYNTAX]) {
    const error = new UnitsGlueError(status, "test", "u", "reason");
    assert.throws(
      (): unknown =>
        call((): never => {
          throw error;
        }),
      status === STATUS.SYNTAX ? /#VALUE!.*u.*reason/ : /#NUM!.*u.*reason/,
    );
  }
  const other = new Error("unchanged");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw other;
      }),
    (error: unknown): boolean => error === other,
  );
});

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const excelLint = gate.slice(
  gate.indexOf("bad=$(grep -RnE 'eslint-" + "disable'"),
  gate.indexOf('[ -d "$JS_TOOLS/node_modules/typescript-eslint" ]'),
);
const prerequisiteHelpers = gate
  .split("\n")
  .filter((line): boolean => line.startsWith("fail() ") || line.startsWith("require_tool() "))
  .join("\n");

await test("Given absent tools, when Excel gate runs, then it fails with the missing tool", (): void => {
  for (const tool of ["eslint", "prettier"]) {
    const result = spawnSync(
      "bash",
      [
        "-c",
        `set -eu; ${prerequisiteHelpers}; command() { [ "$2" != "$MISSING" ]; }; ${excelLint}`,
      ],
      { encoding: "utf8", env: { ...process.env, MISSING: tool }, timeout: 1000 },
    );
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, new RegExp(`required tool ${tool} is not installed`));
    assert.doesNotMatch(result.stdout, /SKIPPED|GATE GREEN/);
  }
});

await test("Given invalid lint exceptions, when checked, then file and line fail", (): void => {
  const check = excelLint.slice(0, excelLint.indexOf("require_tool eslint"));
  const directive = "// eslint-" + "disable";
  for (const comment of [
    directive,
    `${directive}-next-line no-alert`,
    `${directive}-next-line -- reason`,
  ]) {
    const result = spawnSync(
      "bash",
      [
        "-c",
        `set -eu; grep() { if [ "$1" = "-RnE" ]; then printf '%s\\n' "$COMMENT"; else command grep "$@"; fi; }; ${check}`,
      ],
      {
        encoding: "utf8",
        env: { ...process.env, COMMENT: `excel/src/functions.ts:1:${comment}` },
        timeout: 1000,
      },
    );
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stdout, /excel\/src\/functions.ts:1:/);
  }
});
