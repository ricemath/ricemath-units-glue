import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { formatCell } from "../examples/example.ts";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

await test("Given numeric cells, when formatted, then twelve significant digits and zero are preserved", (): void => {
  assert.equal(formatCell(1 / 3), "0.333333333333");
  assert.equal(formatCell(0), "0.00000000000");
  assert.equal(formatCell("kg*m*s^-2"), "kg*m*s^-2");
});

function block(document: string, language: string, after = ""): string {
  const start = document.indexOf(after);
  assert.notEqual(start, -1, `Missing marker: ${after}`);
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)```").exec(document.slice(start));
  assert.ok(match, `Missing ${language} block`);
  return match[1] ?? "";
}

function compareOutput(document: string, output: string): void {
  const expected = block(document, "text", marker).split("\n");
  const actual = output.split("\n");
  const offset = document
    .slice(0, document.indexOf("```text", document.indexOf(marker)))
    .split("\n").length;
  for (let i = 0; i < Math.max(expected.length, actual.length); i++) {
    assert.equal(actual[i], expected[i], `docs/excel.md line ${String(offset + i + 1)}`);
  }
}

await test("Given the guide, when read, then all required sections and every function are documented", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), section);
  }
  for (const section of [
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Checked example",
  ]) {
    assert.ok(document.includes(`### ${section}\n`), section);
  }
  assert.doesNotMatch(document, /TODO/);
  assert.match(document, /owner steps/i);
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) {
    assert.ok(document.includes(`\`UNITSGLUE.${id}\``), id);
    assert.ok(document.includes(`### \`${id}\`\n`), `no section for ${id}`);
    assert.ok(document.includes(`- **Call:** \`=UNITSGLUE.${id}(`), `no call for ${id}`);
  }
});

await test("Given the function sections, when read, then each printed row is a line of the checked example output", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const start = document.indexOf("\n## Functions\n");
  const end = document.indexOf("\n## Errors\n");
  const functionText = document.slice(start, end);
  const printed = functionText
    .split("\n")
    .filter((line) => line.trim().startsWith("=UNITSGLUE.") && line.includes(" | "));
  assert.ok(printed.length >= 6, "the sections print too few rows");
  const checked = block(document, "text", marker).split("\n");
  for (const line of printed)
    assert.ok(checked.includes(line.trim()), `not in the checked output: ${line}`);
});

await test("Given the example, when run over wasm, then the documented output matches every line", (): void => {
  const wasm = process.env.RICEMATH_UNITS_GLUE_WASM;
  assert.ok(wasm, "RICEMATH_UNITS_GLUE_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      fileURLToPath(new URL("../examples/example.ts", import.meta.url)),
      wasm,
    ],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(readFileSync(documentUrl, "utf8"), result.stdout);
});

await test("Given one changed output line, when compared, then the document line is named", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const output = block(document, "text", marker);
  const line = document.slice(0, document.indexOf(output)).split("\n").length;
  const lines = output.split("\n");
  for (let i = 0; i < lines.length - 1; i++) {
    const changed = [...lines];
    changed[i] = `changed${changed[i] ?? ""}`;
    assert.throws(
      (): void => {
        compareOutput(document.replace(output, changed.join("\n")), output);
      },
      new RegExp(`docs/excel.md line ${String(line + i)}`),
    );
  }
  for (const changed of [output.trimEnd(), `${output}unexpected\n`]) {
    assert.throws((): void => {
      compareOutput(document, changed);
    }, /docs\/excel.md line/);
  }
});

await test("Given the example source, when read, then the guide contains it verbatim", (): void => {
  assert.equal(
    block(readFileSync(documentUrl, "utf8"), "ts", "### Checked example"),
    readFileSync(new URL("../examples/example.ts", import.meta.url), "utf8"),
  );
});
