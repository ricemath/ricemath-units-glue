package com.ricemath.unitsglue.kotlin

import com.ricemath.unitsglue.UnitsGlue
import com.ricemath.unitsglue.UnitsGlueException

/** A unit with a double precision value. */
typealias GlueUnit = UnitsGlue.Unit

/** A unit with a single precision value. */
typealias GlueUnitF32 = UnitsGlue.UnitF32

/** An exact fraction. */
typealias Rational = UnitsGlue.Rational

/** A conversion rule: `(v - zero) * ratio * pi^pi`. */
typealias Conversion = UnitsGlue.Conversion

/** A dimension: exponents of kg, m, s, A, K, mol and cd. */
typealias Dimension = UnitsGlue.Dimension

/** A prefix of the table. */
typealias Prefix = UnitsGlue.Prefix

/** An argument row of the signature table, double precision. */
typealias GlueArgument = UnitsGlue.Argument

/** An argument row of the signature table, single precision. */
typealias GlueArgumentF32 = UnitsGlue.ArgumentF32

/** The error that the C library raises. It has `kind()` and `detail()`. */
typealias GlueException = UnitsGlueException

/** The kind of an error. */
typealias ErrorKind = UnitsGlueException.Kind

/** The kind of a C error code. */
fun errorKind(code: Int): ErrorKind = UnitsGlue.errorKind(code)

/** The name of the kind of a C error code. */
fun errorKindName(code: Int): String = UnitsGlue.errorKindName(code)

/** The version of the C library. */
fun version(): String = UnitsGlue.version()

/**
 * The unit of `a * b`.
 *
 * @throws GlueException when the C library rejects the input
 */
fun product(a: GlueUnit, b: GlueUnit): GlueUnit =
    UnitsGlue.product(a, b)

/**
 * The unit of `a / b`.
 *
 * @throws GlueException when the C library rejects the input
 */
fun quotient(a: GlueUnit, b: GlueUnit): GlueUnit =
    UnitsGlue.quotient(a, b)

/**
 * The unit of `u` to the power `k`.
 *
 * @throws GlueException when the C library rejects the input
 */
fun power(u: GlueUnit, k: Int): GlueUnit =
    UnitsGlue.power(u, k)

/**
 * The unit of the root of order `n` of `u`.
 *
 * @throws GlueException when the C library rejects the input
 */
fun root(u: GlueUnit, n: Int): GlueUnit =
    UnitsGlue.root(u, n)

/**
 * The number that changes `u` to its SI unit.
 *
 * @throws GlueException when the C library rejects the input
 */
fun factorValue(u: GlueUnit): Double =
    UnitsGlue.factorValue(u)

/**
 * The exact rule that changes `from` to `to`.
 *
 * @throws GlueException when the C library rejects the input
 */
fun conversion(from: GlueUnit, to: GlueUnit): Conversion =
    UnitsGlue.conversion(from, to)

/**
 * Change `value` from one unit to another.
 *
 * @throws GlueException when the C library rejects the input
 */
fun convert(value: Double, from: GlueUnit, to: GlueUnit): Double =
    UnitsGlue.convert(value, from, to)

/**
 * Change an exact fraction from one unit to another.
 *
 * @throws GlueException when the C library rejects the input
 */
fun convertExact(value: Rational, from: GlueUnit, to: GlueUnit): Rational =
    UnitsGlue.convertExact(value, from, to)

/**
 * The symbol of a unit of the table.
 *
 * @throws GlueException when the C library rejects the input
 */
fun symbolOf(u: GlueUnit): String =
    UnitsGlue.symbolOf(u)

/**
 * The unit of a symbol, with or without a prefix.
 *
 * @throws GlueException when the C library rejects the input
 */
fun findUnit(symbol: String): GlueUnit =
    UnitsGlue.findUnit(symbol)

/**
 * The prefix of a symbol.
 *
 * @throws GlueException when the C library rejects the input
 */
fun findPrefix(symbol: String): Prefix =
    UnitsGlue.findPrefix(symbol)

/**
 * The unit of a unit expression.
 *
 * @throws GlueException when the C library rejects the input
 */
fun parseUnit(text: String): GlueUnit =
    UnitsGlue.parseUnit(text)

/**
 * Change `value` between two unit expressions.
 *
 * @throws GlueException when the C library rejects the input
 */
fun convertText(value: Double, from: String, to: String): Double =
    UnitsGlue.convertText(value, from, to)

/**
 * Write a dimension as SI base units.
 *
 * @throws GlueException when the C library rejects the input
 */
fun formatBase(d: Dimension, capacity: Int = 256): String =
    UnitsGlue.formatBase(d, capacity)

/**
 * The argument rows of a function of another ricemath library.
 *
 * @throws GlueException when the C library rejects the input
 */
fun arguments(krate: String, function: String, variant: String = ""): List<GlueArgument> =
    UnitsGlue.arguments(krate, function, variant)

/**
 * One argument row of a function.
 *
 * @throws GlueException when the C library rejects the input
 */
fun findArgument(krate: String, function: String, variant: String, name: String): GlueArgument =
    UnitsGlue.findArgument(krate, function, variant, name)

/**
 * The rule that changes `unit` to the unit of an argument row.
 *
 * @throws GlueException when the C library rejects the input
 */
fun checkArgument(argument: GlueArgument, unit: GlueUnit): Conversion =
    UnitsGlue.checkArgument(argument, unit)

/**
 * The unit of `a * b`. (single precision)
 *
 * @throws GlueException when the C library rejects the input
 */
fun productF32(a: GlueUnitF32, b: GlueUnitF32): GlueUnitF32 =
    UnitsGlue.product(a, b)

/**
 * The unit of `a / b`. (single precision)
 *
 * @throws GlueException when the C library rejects the input
 */
fun quotientF32(a: GlueUnitF32, b: GlueUnitF32): GlueUnitF32 =
    UnitsGlue.quotient(a, b)

/**
 * The unit of `u` to the power `k`. (single precision)
 *
 * @throws GlueException when the C library rejects the input
 */
fun powerF32(u: GlueUnitF32, k: Int): GlueUnitF32 =
    UnitsGlue.power(u, k)

/**
 * The unit of the root of order `n` of `u`. (single precision)
 *
 * @throws GlueException when the C library rejects the input
 */
fun rootF32(u: GlueUnitF32, n: Int): GlueUnitF32 =
    UnitsGlue.root(u, n)

/**
 * The number that changes `u` to its SI unit. (single precision)
 *
 * @throws GlueException when the C library rejects the input
 */
fun factorValueF32(u: GlueUnitF32): Float =
    UnitsGlue.factorValue(u)

/**
 * The exact rule that changes `from` to `to`. (single precision)
 *
 * @throws GlueException when the C library rejects the input
 */
fun conversionF32(from: GlueUnitF32, to: GlueUnitF32): Conversion =
    UnitsGlue.conversion(from, to)

/**
 * Change `value` from one unit to another. (single precision)
 *
 * @throws GlueException when the C library rejects the input
 */
fun convertF32(value: Float, from: GlueUnitF32, to: GlueUnitF32): Float =
    UnitsGlue.convert(value, from, to)

/**
 * Change an exact fraction from one unit to another. (single precision)
 *
 * @throws GlueException when the C library rejects the input
 */
fun convertExactF32(value: Rational, from: GlueUnitF32, to: GlueUnitF32): Rational =
    UnitsGlue.convertExact(value, from, to)

/**
 * The symbol of a unit of the table. (single precision)
 *
 * @throws GlueException when the C library rejects the input
 */
fun symbolOfF32(u: GlueUnitF32): String =
    UnitsGlue.symbolOf(u)

/**
 * The unit of a symbol, with or without a prefix. (single precision)
 *
 * @throws GlueException when the C library rejects the input
 */
fun findUnitF32(symbol: String): GlueUnitF32 =
    UnitsGlue.findUnitF32(symbol)

/**
 * The prefix of a symbol. (single precision)
 *
 * @throws GlueException when the C library rejects the input
 */
fun findPrefixF32(symbol: String): Prefix =
    UnitsGlue.findPrefixF32(symbol)

/**
 * The unit of a unit expression. (single precision)
 *
 * @throws GlueException when the C library rejects the input
 */
fun parseUnitF32(text: String): GlueUnitF32 =
    UnitsGlue.parseUnitF32(text)

/**
 * Change `value` between two unit expressions. (single precision)
 *
 * @throws GlueException when the C library rejects the input
 */
fun convertTextF32(value: Float, from: String, to: String): Float =
    UnitsGlue.convertText(value, from, to)

/**
 * Write a dimension as SI base units. (single precision)
 *
 * @throws GlueException when the C library rejects the input
 */
fun formatBaseF32(d: Dimension, capacity: Int = 256): String =
    UnitsGlue.formatBaseF32(d, capacity)

/**
 * The argument rows of a function of another ricemath library. (single precision)
 *
 * @throws GlueException when the C library rejects the input
 */
fun argumentsF32(krate: String, function: String, variant: String = ""): List<GlueArgumentF32> =
    UnitsGlue.argumentsF32(krate, function, variant)

/**
 * One argument row of a function. (single precision)
 *
 * @throws GlueException when the C library rejects the input
 */
fun findArgumentF32(krate: String, function: String, variant: String, name: String): GlueArgumentF32 =
    UnitsGlue.findArgumentF32(krate, function, variant, name)

/**
 * The rule that changes `unit` to the unit of an argument row. (single precision)
 *
 * @throws GlueException when the C library rejects the input
 */
fun checkArgumentF32(argument: GlueArgumentF32, unit: GlueUnitF32): Conversion =
    UnitsGlue.checkArgument(argument, unit)

/**
 * Change a list of numbers in place. All numbers change or none changes.
 *
 * @throws GlueException when the C library rejects the input
 */
fun convertSlice(values: DoubleArray, from: GlueUnit, to: GlueUnit): Unit =
    UnitsGlue.convertSlice(values, from, to)

/**
 * Change a list of numbers in place, single precision.
 *
 * @throws GlueException when the C library rejects the input
 */
fun convertSliceF32(values: FloatArray, from: GlueUnitF32, to: GlueUnitF32): Unit =
    UnitsGlue.convertSlice(values, from, to)
