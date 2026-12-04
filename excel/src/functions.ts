import { STATUS, UnitsGlueError } from "../../wasm/js/units-glue.js";
import type { Unit } from "../../wasm/js/units-glue.js";
import { call, engine } from "./engine.ts";

type UnitRow = (number | string)[][];

function row(u: Unit): UnitRow {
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

function integer(value: number, name: string, min: number): number {
  if (!Number.isInteger(value) || value < min || value > 2147483647) {
    throw new UnitsGlueError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      name,
      `integer in ${String(min)}..2147483647 required`,
    );
  }
  return value;
}

/**
 * Multiply two linear units.
 * @customfunction PRODUCT
 * @param a Linear unit expression; exponents i32, factor i128, pi in -4..4.
 * @param b Linear unit expression; exponents i32, factor i128, pi in -4..4.
 * @returns Unit row: kg,m,s,A,K,mol,cd exponents, pi, factor_num, factor_den, offset_num, offset_den, value (SI factor). Exact integers are digit text.
 */
export function product(a: string, b: string): UnitRow {
  return call(() =>
    row(engine().f64.product(engine().f64.parseUnit(a), engine().f64.parseUnit(b))),
  );
}

/**
 * Divide two linear units.
 * @customfunction QUOTIENT
 * @param a Linear unit expression; exponents i32, factor i128, pi in -4..4.
 * @param b Linear unit expression; exponents i32, factor i128, pi in -4..4.
 * @returns Unit row: kg,m,s,A,K,mol,cd exponents, pi, factor_num, factor_den, offset_num, offset_den, value (SI factor). Exact integers are digit text.
 */
export function quotient(a: string, b: string): UnitRow {
  return call(() =>
    row(engine().f64.quotient(engine().f64.parseUnit(a), engine().f64.parseUnit(b))),
  );
}

/**
 * Raise a linear unit to an integer power.
 * @customfunction POWER
 * @param u Linear unit expression; resulting exponents i32, factor i128, pi in -4..4.
 * @param k Dimensionless integer in -2147483648..2147483647; zero gives the unit one.
 * @returns Unit row: kg,m,s,A,K,mol,cd exponents, pi, factor_num, factor_den, offset_num, offset_den, value (SI factor). Exact integers are digit text.
 */
export function power(u: string, k: number): UnitRow {
  return call(() =>
    row(engine().f64.power(engine().f64.parseUnit(u), integer(k, "k", -2147483648))),
  );
}

/**
 * Take an exact integer root of a linear unit.
 * @customfunction ROOT
 * @param u Linear unit expression; exponents and pi divisible by n, factor an exact nth power.
 * @param n Dimensionless integer in 1..2147483647.
 * @returns Unit row: kg,m,s,A,K,mol,cd exponents, pi, factor_num, factor_den, offset_num, offset_den, value (SI factor). Exact integers are digit text.
 */
export function root(u: string, n: number): UnitRow {
  return call(() => row(engine().f64.root(engine().f64.parseUnit(u), integer(n, "n", 1))));
}
