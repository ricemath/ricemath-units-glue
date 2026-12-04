import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

type Cell = number | string;
export type Row = Cell[][];
const view = new DataView(new ArrayBuffer(8));
export function bits(value: number): string {
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, "0");
}
export function numbers(text: string): number[] {
  return text === "-"
    ? []
    : text.split(",").map((hex): number => {
        assert.match(hex, /^[0-9a-f]{16}$/);
        view.setBigUint64(0, BigInt(`0x${hex}`), true);
        return view.getFloat64(0, true);
      });
}
export function fixture(name: string): string[][] {
  return readFileSync(new URL(`../../../tests/fixtures/${name}`, import.meta.url), "utf8")
    .trimEnd()
    .split("\n")
    .filter((line): boolean => !line.startsWith("#"))
    .slice(1)
    .map((line): string[] => line.split("\t"));
}
export function results(): string[][] {
  const path = process.env.RICEMATH_UNITS_GLUE_RESULTS;
  assert.ok(path, "RICEMATH_UNITS_GLUE_RESULTS must name the native results file");
  const lines = readFileSync(path, "utf8").trimEnd().split("\n");
  assert.equal(lines.pop(), `END ${String(lines.length)}`);
  return lines.map((line): string[] => {
    const columns = line.split("\t");
    assert.equal(columns.length, 8);
    assert.equal(columns[0], "R");
    return columns;
  });
}
export class Reader {
  private i = 0;
  private readonly values: number[];
  constructor(values: number[]) {
    this.values = values;
  }
  number(): number {
    const n = this.values[this.i++];
    assert.notEqual(n, undefined);
    return n as number;
  }
  big(): string {
    let n = 0n;
    for (const shift of [0n, 32n, 64n, 96n]) n |= BigInt(this.number()) << shift;
    return String(BigInt.asIntN(128, n));
  }
  unit(): Row {
    return [
      [
        ...Array.from({ length: 8 }, (): number => this.number()),
        this.big(),
        this.big(),
        this.big(),
        this.big(),
        this.number(),
      ],
    ];
  }
  rational(): Row {
    return [[this.big(), this.big()]];
  }
  conversion(): Row {
    return [[...this.rational().flat(), this.number(), ...this.rational().flat()]];
  }
  text(count = this.values.length - this.i): string {
    return new TextDecoder().decode(
      Uint8Array.from(Array.from({ length: count }, (): number => this.number())),
    );
  }
  lp(): string {
    return this.text(this.number());
  }
  argument(): Row {
    const role = this.number(),
      unit = this.unit();
    return [[...Array.from({ length: 6 }, (): string => this.lp()), role, ...unit.flat()]];
  }
}
