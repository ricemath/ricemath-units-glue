/** Exact integers use bigint; float values in either precision use number. */
export interface Rational { readonly num: bigint; readonly den: bigint; }
export interface Unit {
  readonly exponents: readonly number[];
  readonly pi: number;
  readonly factor_num: bigint;
  readonly factor_den: bigint;
  readonly offset_num: bigint;
  readonly offset_den: bigint;
  readonly value: number;
}
export interface Conversion { readonly ratio: Rational; readonly pi: number; readonly zero: Rational; }
export interface Prefix { readonly symbol: string; readonly name: string; readonly exponent: number; }
export interface Argument {
  readonly krate: string;
  readonly function: string;
  readonly variant: string;
  readonly name: string;
  readonly stated: string;
  readonly expression: string;
  readonly role: number;
  readonly unit: Unit;
}
export const STATUS: Readonly<{
  OK: 0; INVALID_INPUT: 1; SYNTAX: 2; UNKNOWN_UNIT: 3; PREFIX_NOT_ALLOWED: 4;
  AFFINE_IN_COMPOUND: 5; DIMENSION_MISMATCH: 6; NO_VALUE: 7; NULL_POINTER: 8;
  PANIC: 9; UNKNOWN_ERROR: 10; BAD_CALL: 100;
}>;
export class UnitsGlueError extends Error {
  readonly status: number;
  readonly code: string;
  readonly input: string;
  readonly reason: string;
  constructor(status: number, code: string, input?: string, reason?: string);
}
/** A value with its standard deviation, in the unit of the value. */
export interface Measured {
  readonly value: number;
  readonly stdDev: number;
}
export interface Functions {
  call(name: string, args: readonly number[]): readonly number[];
  product(a: Unit, b: Unit): Unit;
  quotient(a: Unit, b: Unit): Unit;
  power(u: Unit, k: number): Unit;
  root(u: Unit, n: number): Unit;
  factorValue(u: Unit): number;
  conversion(from: Unit, to: Unit): Conversion;
  convert(value: number, from: Unit, to: Unit): number;
  convert(value: Measured, from: Unit, to: Unit): Measured;
  convertExact(value: Rational, from: Unit, to: Unit): Rational;
  formatBase(exponents: readonly number[], bufferSize: number): string;
  symbolOf(u: Unit): string;
  findUnit(symbol: string): Unit;
  findPrefix(symbol: string): Prefix;
  parseUnit(text: string): Unit;
  convertText(value: number, from: string, to: string): number;
  convertText(value: Measured, from: string, to: string): Measured;
  arguments(krate: string, functionName: string, variant: string): readonly Argument[];
  findArgument(krate: string, functionName: string, variant: string, name: string): Argument;
  checkArgument(argument: Argument, unit: Unit): Conversion;
}
export interface Loaded {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Functions;
  readonly f32: Functions;
}
/** With no argument, loads units-glue.wasm packaged next to units-glue.js. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Loaded>;
