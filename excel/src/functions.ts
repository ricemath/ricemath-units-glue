import { STATUS, UnitsGlueError } from "../../wasm/js/units-glue.js";
import type { Unit, Rational, Conversion, Argument } from "../../wasm/js/units-glue.js";
import { call, engine } from "./engine.ts";
type Row = (number | string)[][];
type UnitInput = string | Row;
function invalid(name: string): never {
  throw new UnitsGlueError(STATUS.INVALID_INPUT, "invalid_input", name, "invalid record");
}
function exact(value: string, name: string): bigint {
  if (!/^-?\d+$/.test(value)) invalid(name);
  const n = BigInt(value);
  if (BigInt.asIntN(128, n) !== n) invalid(name);
  return n;
}
function decodeUnit(input: UnitInput): Unit {
  if (typeof input === "string") return engine().f64.parseUnit(input);
  const cells = input.flat();
  if (cells.length !== 13) invalid("u");
  const number = (i: number): number => Number(cells[i]);
  const big = (i: number): bigint => exact(String(cells[i]), "u");
  return {
    exponents: cells.slice(0, 7).map((n): number => integer(Number(n), "u", -2147483648)),
    pi: integer(number(7), "u", -4, 4),
    factor_num: big(8),
    factor_den: big(9),
    offset_num: big(10),
    offset_den: big(11),
    value: number(12),
  };
}
function rationalRow(r: Rational): Row {
  return [[String(r.num), String(r.den)]];
}
function conversionRow(c: Conversion): Row {
  return [[...rationalRow(c.ratio).flat(), c.pi, ...rationalRow(c.zero).flat()]];
}
function argumentRow(a: Argument): Row {
  return [
    [a.krate, a.function, a.variant, a.name, a.stated, a.expression, a.role, ...row(a.unit).flat()],
  ];
}
function row(u: Unit): Row {
  const exactFields = [u.factor_num, u.factor_den, u.offset_num, u.offset_den].map(String);
  return [[...u.exponents, u.pi, ...exactFields, u.value]];
}
function integer(value: number, name: string, min: number, max = 2147483647): number {
  if (!Number.isInteger(value) || value < min || value > max) invalid(name);
  return value;
}
/**
 * Multiply two linear units.
 * @customfunction PRODUCT
 * @param a Linear unit text or unit row; exponents i32, factor i128, pi in -4..4.
 * @param b Linear unit text or unit row; exponents i32, factor i128, pi in -4..4.
 * @returns Unit row: kg,m,s,A,K,mol,cd exponents, pi, factor_num, factor_den, offset_num, offset_den, value (SI factor). Exact integers are digit text.
 */
export function product(a: UnitInput, b: UnitInput): Row {
  return call(() => row(engine().f64.product(decodeUnit(a), decodeUnit(b))));
}
/**
 * Divide two linear units.
 * @customfunction QUOTIENT
 * @param a Linear unit text or unit row; exponents i32, factor i128, pi in -4..4.
 * @param b Linear unit text or unit row; exponents i32, factor i128, pi in -4..4.
 * @returns Unit row: kg,m,s,A,K,mol,cd exponents, pi, factor_num, factor_den, offset_num, offset_den, value (SI factor). Exact integers are digit text.
 */
export function quotient(a: UnitInput, b: UnitInput): Row {
  return call(() => row(engine().f64.quotient(decodeUnit(a), decodeUnit(b))));
}
/**
 * Raise a linear unit to an integer power.
 * @customfunction POWER
 * @param u Linear unit text or unit row; resulting exponents i32, factor i128, pi in -4..4.
 * @param k Dimensionless integer in -2147483648..2147483647; zero gives the unit one.
 * @returns Unit row: kg,m,s,A,K,mol,cd exponents, pi, factor_num, factor_den, offset_num, offset_den, value (SI factor). Exact integers are digit text.
 */
export function power(u: UnitInput, k: number): Row {
  return call(() => row(engine().f64.power(decodeUnit(u), integer(k, "k", -2147483648))));
}
/**
 * Take an exact integer root of a linear unit.
 * @customfunction ROOT
 * @param u Linear unit text or unit row; exponents and pi divisible by n, factor an exact nth power.
 * @param n Dimensionless integer in 1..2147483647.
 * @returns Unit row: kg,m,s,A,K,mol,cd exponents, pi, factor_num, factor_den, offset_num, offset_den, value (SI factor). Exact integers are digit text.
 */
export function root(u: UnitInput, n: number): Row {
  return call(() => row(engine().f64.root(decodeUnit(u), integer(n, "n", 1))));
}
function rational(value: string): Rational {
  const [num = "", den = ""] = value.split("/");
  if (value.split("/").length !== 2) invalid("value");
  return { num: exact(num, "value"), den: exact(den, "value") };
}
function argumentInput(input: Row): Argument {
  const a = input.flat();
  if (a.length !== 20) invalid("argument");
  return {
    krate: String(a[0]),
    function: String(a[1]),
    variant: String(a[2]),
    name: String(a[3]),
    stated: String(a[4]),
    expression: String(a[5]),
    role: integer(Number(a[6]), "role", 0, 1),
    unit: decodeUnit([a.slice(7)]),
  };
}
/**
 * Evaluate a linear unit factor.
 * @customfunction FACTOR_VALUE
 * @param u Linear unit text or unit row; exponents i32, factor i128, pi -4..4.
 * @returns SI factor, dimensionless.
 */
export function factor_value(u: UnitInput): number {
  return call(() => engine().f64.factorValue(decodeUnit(u)));
}
/**
 * Find the exact conversion map.
 * @customfunction CONVERSION
 * @param from Source unit text or unit row; same dimension as to.
 * @param to Target unit text or unit row; exact ratio and zero fit i128.
 * @returns Row: ratio numerator, denominator, pi, zero numerator, denominator; exact integers as digit text.
 */
export function conversion(from: UnitInput, to: UnitInput): Row {
  return call(() => conversionRow(engine().f64.conversion(decodeUnit(from), decodeUnit(to))));
}
/**
 * Convert a finite value between units.
 * @customfunction CONVERT
 * @param value Finite value in from units; result must be finite.
 * @param from Source unit text or unit row; same dimension as to.
 * @param to Target unit text or unit row; ratio must be finite and normal.
 * @returns Value in to units.
 */
export function convert(value: number, from: UnitInput, to: UnitInput): number {
  return call(() => engine().f64.convert(value, decodeUnit(from), decodeUnit(to)));
}
/**
 * Convert an exact rational value.
 * @customfunction CONVERT_EXACT
 * @param value Value in from units as numerator/denominator; each signed i128, denominator nonzero.
 * @param from Source unit text or unit row; same dimension as to.
 * @param to Target unit text or unit row; rational conversion, arithmetic fits i128.
 * @returns Row: numerator, denominator in to units, as digit text.
 */
export function convert_exact(value: string, from: UnitInput, to: UnitInput): Row {
  return call(() =>
    rationalRow(engine().f64.convertExact(rational(value), decodeUnit(from), decodeUnit(to))),
  );
}
/**
 * Format a dimension in SI base units.
 * @customfunction FORMAT_BASE
 * @param d Seven dimensionless i32 exponents, kg,m,s,A,K,mol,cd; range read row by row.
 * @param buf Buffer length in bytes, integer 0..2147483647; text must fit.
 * @returns SI base unit expression.
 */
export function format_base(d: number[][], buf: number): string {
  return call(() =>
    engine().f64.formatBase(
      d.flat().map((n): number => integer(n, "d", -2147483648)),
      integer(buf, "buf", 0),
    ),
  );
}
/**
 * Find the first matching table symbol.
 * @customfunction SYMBOL_OF
 * @param u Unit text or unit row equal to a table unit; exponents i32, factor i128, pi -4..4.
 * @returns Unit symbol.
 */
export function symbol_of(u: UnitInput): string {
  return call(() => engine().f64.symbolOf(decodeUnit(u)));
}
/**
 * Look up a case-sensitive unit symbol.
 * @customfunction FIND_UNIT
 * @param symbol Unit symbol, optionally with an allowed SI prefix.
 * @returns Unit row: kg,m,s,A,K,mol,cd,pi,factor_num,factor_den,offset_num,offset_den,value (SI); integers as digit text.
 */
export function find_unit(symbol: string): Row {
  return call(() => row(engine().f64.findUnit(symbol)));
}
/**
 * Look up a case-sensitive SI prefix.
 * @customfunction FIND_PREFIX
 * @param symbol Exact prefix symbol, including da, micro sign or u.
 * @returns Row: symbol, name, dimensionless decimal exponent.
 */
export function find_prefix(symbol: string): Row {
  return call(() => {
    const p = engine().f64.findPrefix(symbol);
    return [[p.symbol, p.name, p.exponent]];
  });
}
/**
 * Parse a unit expression.
 * @customfunction PARSE_UNIT
 * @param text Unit text; exponents -99..99, at most eight open parentheses; affine units only alone.
 * @returns Unit row: kg,m,s,A,K,mol,cd,pi,factor_num,factor_den,offset_num,offset_den,value (SI); integers as digit text.
 */
export function parse_unit(text: string): Row {
  return call(() => row(engine().f64.parseUnit(text)));
}
/**
 * Convert a value between unit expressions.
 * @customfunction CONVERT_TEXT
 * @param value Finite value in from units; result must be finite.
 * @param from Source unit text; exponents -99..99, eight open parentheses maximum.
 * @param to Target unit text of the same dimension; absolute temperatures allowed.
 * @returns Value in to units.
 */
export function convert_text(value: number, from: string, to: string): number {
  return call(() => engine().f64.convertText(value, from, to));
}
/**
 * Convert a value with its standard deviation between unit expressions.
 * @customfunction CONVERT_TEXT_U
 * @param value Finite value in from units; result must be finite.
 * @param std_dev Standard deviation in from units; zero means exact; negative, infinite or NaN is an error that names std_dev. A temperature std_dev is a difference: only the factor applies.
 * @param from Source unit text; exponents -99..99, eight open parentheses maximum.
 * @param to Target unit text of the same dimension; absolute temperatures allowed.
 * @returns Row: value in to units, std_dev in to units.
 */
export function convert_text_u(value: number, std_dev: number, from: string, to: string): Row {
  return call(() => {
    const result = engine().f64.convertText({ value, stdDev: std_dev }, from, to);
    return [[result.value, result.stdDev]];
  });
}
/**
 * List the stated arguments in table order.
 * @customfunction ARGUMENTS
 * @param krate Exact crate name in the signature table.
 * @param fn Exact function name in the crate.
 * @param variant Exact variant name in the function.
 * @returns Column of JSON argument rows: krate,function,variant,name,stated,expression,role (0 input,1 output), then unit row fields.
 */
function signatureArguments(krate: string, fn: string, variant: string): string[][] {
  return call(() =>
    engine()
      .f64.arguments(krate, fn, variant)
      .map((a): string[] => [JSON.stringify(argumentRow(a).flat())]),
  );
}
/**
 * Find one stated argument.
 * @customfunction FIND_ARGUMENT
 * @param krate Exact crate name in the signature table.
 * @param fn Exact function name in the crate.
 * @param variant Exact variant name in the function.
 * @param name Exact argument name in the variant.
 * @returns Row: krate,function,variant,name,stated,expression,role (0 input,1 output), then unit row fields (SI).
 */
export function find_argument(krate: string, fn: string, variant: string, name: string): Row {
  return call(() => argumentRow(engine().f64.findArgument(krate, fn, variant, name)));
}
/**
 * Check a caller unit against a stated argument.
 * @customfunction CHECK_ARGUMENT
 * @param argument Argument row from FIND_ARGUMENT; unit exponents i32, factor i128, pi -4..4.
 * @param unit Caller unit text or unit row; same dimension as the argument unit.
 * @returns Row: ratio numerator, denominator, pi, zero numerator, denominator; exact integers as digit text.
 */
export function check_argument(argument: Row, unit: UnitInput): Row {
  return call(() =>
    conversionRow(engine().f64.checkArgument(argumentInput(argument), decodeUnit(unit))),
  );
}
export { signatureArguments as arguments };

// The ids and column counts are the bulk ABI defined by src/bulk.rs.
const bulkEntries = [
  { name: "convert", inputs: 3, outputs: 1 },
  { name: "convert" + "_u", inputs: 4, outputs: 2 },
  { name: "factor_value", inputs: 1, outputs: 1 },
];

/**
 * Find the id of a bulk function by its exact name.
 * @customfunction BULK_FIND
 * @param name Exact bulk function name; see BULK_FIND in the guide.
 * @returns Bulk function id, or -1 for an unknown name.
 */
export function bulk_find(name: string): number {
  return bulkEntries.findIndex((entry): boolean => entry.name === name);
}

/**
 * Read the packed column counts of a bulk function.
 * @customfunction BULK_SHAPE
 * @param functionId Bulk function id as an unsigned 32-bit integer.
 * @returns Input count plus 256 times output count, or -1 for an unknown id.
 */
export function bulk_shape(functionId: number): number {
  return call((): number => {
    integer(functionId, "function", 0, 4294967295);
    const entry = bulkEntries.at(functionId);
    return entry ? entry.inputs + 256 * entry.outputs : -1;
  });
}
