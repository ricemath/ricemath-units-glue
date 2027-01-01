import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import * as functions from "../src/functions.ts";
import { bulk_find, bulk_shape } from "../src/functions.ts";

const names = [
  "bulk_find",
  "bulk_shape",
  "call_batch",
  "call_batch_stats",
  "convert_table",
  "stats_merge",
  "summary_count",
  "summary_failed",
  "summary_init",
  "summary_max",
  "summary_mean",
  "summary_merge",
  "summary_min",
  "summary_std_dev",
];

await test("Given the fourteen C functions, when Excel coverage is checked, then each has a cell function or a technical reason", (): void => {
  const coverage = readFileSync(
    new URL("../../docs/language-coverage.md", import.meta.url),
    "utf8",
  );
  const gaps = readFileSync(
    new URL("../../tools/language_gaps/excel.txt", import.meta.url),
    "utf8",
  ).split("\n");
  const exports: Record<string, unknown> = functions;
  for (const name of names) {
    assert.ok(!gaps.includes(name), name);
    if (typeof exports[name] === "function") continue;
    const row = coverage
      .split("\n")
      .find((line): boolean => line.startsWith(`| excel | ${name} |`));
    assert.ok(row, name);
    assert.doesNotMatch(row, /later|not yet|to do/i);
    assert.match(row, /record|opaque/);
  }
});

await test("Given the Rust bulk table, when scalar lookups replay its entries, then ids and packed shapes agree", (): void => {
  const source = readFileSync(new URL("../../src/bulk.rs", import.meta.url), "utf8");
  const entries = [
    ...source.matchAll(
      /BulkFunction\s*\{\s*id:\s*(\d+),\s*name:\s*"([^"]+)",\s*inputs:\s*&\[([^\]]*)\],\s*outputs:\s*&\[([^\]]*)\]/g,
    ),
  ];
  assert.equal(entries.length, 3);
  for (const [, id = "", name = "", inputs = "", outputs = ""] of entries) {
    const count = (text: string): number => [...text.matchAll(/"[^"]+"/g)].length;
    assert.equal(bulk_find(name), Number(id));
    assert.equal(bulk_shape(Number(id)), count(inputs) + 256 * count(outputs));
  }
});

await test("Given unknown names and ids, when looked up, then sentinels and input errors match the cell contract", (): void => {
  for (const name of ["", "CONVERT", "convertU", "convert ", "unknown", "µ", "convert\0"]) {
    assert.equal(bulk_find(name), -1);
  }
  for (const id of [3, 2147483648, 4294967295]) assert.equal(bulk_shape(id), -1);
  for (const id of [-1, 0.5, NaN, Infinity, -Infinity, 4294967296]) {
    assert.throws((): number => bulk_shape(id), /#NUM!.*function/);
  }
});
