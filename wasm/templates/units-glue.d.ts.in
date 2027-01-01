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
  convert<V extends number | Measured>(value: V, from: Unit, to: Unit): V extends number ? number : Measured;
  convertExact(value: Rational, from: Unit, to: Unit): Rational;
  formatBase(exponents: readonly number[], bufferSize: number): string;
  symbolOf(u: Unit): string;
  findUnit(symbol: string): Unit;
  findPrefix(symbol: string): Prefix;
  parseUnit(text: string): Unit;
  convertText<V extends number | Measured>(value: V, from: string, to: string): V extends number ? number : Measured;
  arguments(krate: string, functionName: string, variant: string): readonly Argument[];
  findArgument(krate: string, functionName: string, variant: string, name: string): Argument;
  checkArgument(argument: Argument, unit: Unit): Conversion;
  convertTable(input: TableInput): TableResult;
}
/** The inputs of `convertTable`: `values[i]` is in the unit text `fromUnits[i]`. */
export interface TableInput {
  readonly values: ArrayLike<number>;
  readonly fromUnits: readonly string[];
  readonly toUnit: string;
}
/** The result of `convertTable`; a bad row has NaN in `values` and its status code in `errors`. */
export interface TableResult {
  readonly values: readonly number[];
  readonly errors: ReadonlyArray<number | null>;
  readonly converted: number;
  readonly failed: number;
  readonly firstFailed: number | null;
  readonly dimension: readonly number[];
}
/** A column: a Float64Array, or a number for one value used for each row. */
export type Column = Float64Array | number;
/** The results of a bulk call: a column for each result, and a status code for each row. */
export interface BulkResult {
  readonly status: Int32Array;
  /** Present when the options asked for statistics. */
  readonly statistics?: BulkStatistics;
  readonly [name: string]: Float64Array | Int32Array | BulkStatistics | undefined;
}
/** The statistics of one result column. A failed row is counted in `failed` and left out of the rest; a field that does not exist is NaN (a row is 0). */
export interface ColumnStatistics {
  readonly count: number;
  readonly failed: number;
  readonly mean: number;
  readonly stdDev: number;
  readonly minRow: number;
  readonly min: number;
  readonly maxRow: number;
  readonly max: number;
}
/** The statistics of a bulk call, a named object for each result column. Pass it as `statistics` of a later call to continue over chunks. */
export interface BulkStatistics {
  readonly handle: number;
  readonly columns: { readonly [name: string]: ColumnStatistics };
}
/** The options of a bulk call (the last argument). `statistics` is `true` or the statistics of an earlier chunk; `firstRow` is the number of the first row of this call in the whole file. */
export interface BulkOptions {
  readonly statistics?: boolean | BulkStatistics;
  readonly firstRow?: number;
}
/** One module call for a whole column; a bad row has NaN results and a status that is not 0. */
export interface Bulk {
  call(name: string, ...columns: Array<Column | BulkOptions>): BulkResult;
  /** Merge two statistics (the parts of two workers) into new statistics; the module does the merge. */
  mergeStatistics(a: BulkStatistics, b: BulkStatistics): BulkStatistics;
  /** The index of a unit symbol in the unit table, as a bulk call takes a unit. */
  unitIndex(symbol: string): number;
  /** Columns: value, from, to (a unit is its index in the unit table). */
  convert(value: Column, from: Column, to: Column, options?: BulkOptions): BulkResult;
  convertU(value: Column, stdDev: Column, from: Column, to: Column, options?: BulkOptions): BulkResult;
  factorValue(unit: Column, options?: BulkOptions): BulkResult;
}
export interface Loaded {
  readonly bulk: Bulk;
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Functions;
  readonly f32: Functions;
}
/** With no argument, loads units-glue.wasm packaged next to units-glue.js. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Loaded>;
