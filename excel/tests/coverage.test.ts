import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import * as functions from "../src/functions.ts";

const names = [
  "bulk_find", "bulk_shape", "call_batch", "call_batch_stats", "convert_table",
  "stats_merge", "summary_count", "summary_failed", "summary_init", "summary_max",
  "summary_mean", "summary_merge", "summary_min", "summary_std_dev",
];

await test("Given the fourteen C functions, when Excel coverage is checked, then each has a cell function or a technical reason", (): void => {
  const coverage = readFileSync(new URL("../../docs/language-coverage.md", import.meta.url), "utf8");
  const gaps = readFileSync(new URL("../../tools/language_gaps/excel.txt", import.meta.url), "utf8").split("\n");
  const exports: Record<string, unknown> = functions;
  for (const name of names) {
    assert.ok(!gaps.includes(name), name);
    if (typeof exports[name] === "function") continue;
    const row = coverage.split("\n").find((line): boolean => line.startsWith(`| excel | ${name} |`));
    assert.ok(row, name);
    assert.doesNotMatch(row, /later|not yet|to do/i);
    assert.match(row, /record|opaque/);
  }
});

await test("Given the Rust bulk table, when scalar lookups replay its entries, then ids and packed shapes agree", (): void => {
  const exports: Record<string, unknown> = functions;
  const find = exports.bulk_find;
  const shape = exports.bulk_shape;
  assert.equal(typeof find, "function");
  assert.equal(typeof shape, "function");
  const source = readFileSync(new URL("../../src/bulk.rs", import.meta.url), "utf8");
  const entries = [...source.matchAll(/BulkFunction\s*\{\s*id:\s*(\d+),\s*name:\s*"([^"]+)",\s*inputs:\s*&\[([^\]]*)\],\s*outputs:\s*&\[([^\]]*)\]/g)];
  assert.equal(entries.length, 3);
  for (const [, id = "", name = "", inputs = "", outputs = ""] of entries) {
    const count = (text: string): number => [...text.matchAll(/"[^"]+"/g)].length;
    assert.equal(Reflect.apply(find as (...args: unknown[]) => unknown, undefined, [name]), Number(id));
    assert.equal(Reflect.apply(shape as (...args: unknown[]) => unknown, undefined, [Number(id)]), count(inputs) + 256 * count(outputs));
  }
});
