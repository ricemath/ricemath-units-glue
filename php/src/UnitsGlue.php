<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

use FFI;
use FFI\CData;

/**
 * Convert values between units. Each function that has a single precision form has a second name that ends in
 * `F32`. A rejected call throws {@see UnitsGlueException}.
 */
final class UnitsGlue
{
    private const PREFIX = 'rm_unitsglue_';

    private function __construct()
    {
    }

    /** Call a C function with the detail struct last, and check the code. */
    private static function call(string $name, bool $single, mixed ...$args): void
    {
        $detail = Native::detail();
        $function = self::PREFIX . $name . ($single ? '_f32' : '');
        $code = Native::ffi()->$function(...$args, ...[FFI::addr($detail)]);
        Native::check($code, $detail);
    }

    private static function unitOp(string $name, bool $single, Unit $a, Unit|int $b): Unit
    {
        $out = Native::ffi()->new($single ? 'RmUnitsglueUnit_f32' : 'RmUnitsglueUnit');
        $second = $b instanceof Unit ? FFI::addr(Native::unitIn($b, $single)) : $b;
        $first = Native::unitIn($a, $single);
        self::call($name, $single, FFI::addr($first), $second, FFI::addr($out));
        return Native::unitOut($out);
    }

    /** The product of two linear units. */
    public static function product(Unit $a, Unit $b): Unit
    {
        return self::unitOp('product', false, $a, $b);
    }

    /** The product of two linear units, single precision. */
    public static function productF32(Unit $a, Unit $b): Unit
    {
        return self::unitOp('product', true, $a, $b);
    }

    /** The quotient `a / b` of two linear units. */
    public static function quotient(Unit $a, Unit $b): Unit
    {
        return self::unitOp('quotient', false, $a, $b);
    }

    /** The quotient `a / b` of two linear units, single precision. */
    public static function quotientF32(Unit $a, Unit $b): Unit
    {
        return self::unitOp('quotient', true, $a, $b);
    }

    /** The power `u ^ k` of a linear unit. */
    public static function power(Unit $u, int $k): Unit
    {
        return self::unitOp('power', false, $u, $k);
    }

    /** The power `u ^ k` of a linear unit, single precision. */
    public static function powerF32(Unit $u, int $k): Unit
    {
        return self::unitOp('power', true, $u, $k);
    }

    /** The root of order `n` of a linear unit. */
    public static function root(Unit $u, int $n): Unit
    {
        return self::unitOp('root', false, $u, $n);
    }

    /** The root of order `n` of a linear unit, single precision. */
    public static function rootF32(Unit $u, int $n): Unit
    {
        return self::unitOp('root', true, $u, $n);
    }

    private static function factor(Unit $u, bool $single): float
    {
        $out = Native::ffi()->new($single ? 'float[1]' : 'double[1]');
        $in = Native::unitIn($u, $single);
        self::call('factor_value', $single, FFI::addr($in), $out);
        return (float) $out[0];
    }

    /** The value of the factor of a unit. */
    public static function factorValue(Unit $u): float
    {
        return self::factor($u, false);
    }

    /** The value of the factor of a unit, single precision. */
    public static function factorValueF32(Unit $u): float
    {
        return self::factor($u, true);
    }

    private static function conversionOf(Unit $from, Unit $to, bool $single): Conversion
    {
        $out = Native::ffi()->new('RmUnitsglueConversion');
        $a = Native::unitIn($from, $single);
        $b = Native::unitIn($to, $single);
        self::call('conversion', $single, FFI::addr($a), FFI::addr($b), FFI::addr($out));
        return Native::conversionOut($out);
    }

    /** The conversion map from one unit to another. */
    public static function conversion(Unit $from, Unit $to): Conversion
    {
        return self::conversionOf($from, $to, false);
    }

    /** The conversion map from one unit to another, single precision. */
    public static function conversionF32(Unit $from, Unit $to): Conversion
    {
        return self::conversionOf($from, $to, true);
    }

    private static function convertValue(float $value, Unit $from, Unit $to, bool $single): float
    {
        $out = Native::ffi()->new($single ? 'float[1]' : 'double[1]');
        $a = Native::unitIn($from, $single);
        $b = Native::unitIn($to, $single);
        self::call('convert', $single, $value, FFI::addr($a), FFI::addr($b), $out);
        return (float) $out[0];
    }

    /** Convert `value` from one unit to another. */
    public static function convert(float $value, Unit $from, Unit $to): float
    {
        return self::convertValue($value, $from, $to, false);
    }

    /** Convert `value` from one unit to another, single precision. */
    public static function convertF32(float $value, Unit $from, Unit $to): float
    {
        return self::convertValue($value, $from, $to, true);
    }

    private static function convertFraction(Rational $value, Unit $from, Unit $to, bool $single): Rational
    {
        $out = Native::ffi()->new('RmUnitsglueRational');
        $in = Native::rationalIn($value);
        $a = Native::unitIn($from, $single);
        $b = Native::unitIn($to, $single);
        self::call('convert_exact', $single, FFI::addr($in), FFI::addr($a), FFI::addr($b), FFI::addr($out));
        return Native::rationalOut($out);
    }

    /** Convert an exact fraction from one unit to another. */
    public static function convertExact(Rational $value, Unit $from, Unit $to): Rational
    {
        return self::convertFraction($value, $from, $to, false);
    }

    /** Convert an exact fraction from one unit to another, single precision units. */
    public static function convertExactF32(Rational $value, Unit $from, Unit $to): Rational
    {
        return self::convertFraction($value, $from, $to, true);
    }

    /**
     * The base form of 7 exponents, for example `kg*m^-1*s^-2`.
     *
     * @param list<int> $exponents the 7 exponents, in the order kg, m, s, A, K, mol, cd
     * @param int $capacity the size of the byte buffer
     */
    public static function formatBase(array $exponents, int $capacity = 256): string
    {
        return self::format($exponents, $capacity, false);
    }

    /**
     * The base form of 7 exponents, single precision name.
     *
     * @param list<int> $exponents the 7 exponents
     */
    public static function formatBaseF32(array $exponents, int $capacity = 256): string
    {
        return self::format($exponents, $capacity, true);
    }

    /** @param list<int> $exponents */
    private static function format(array $exponents, int $capacity, bool $single): string
    {
        if ($capacity < 0 || count($exponents) !== 7) {
            throw new \InvalidArgumentException('Need 7 exponents and a capacity of 0 or more');
        }
        $d = Native::ffi()->new('int32_t[7]');
        foreach (array_values($exponents) as $i => $e) {
            $d[$i] = $e;
        }
        $buffer = Native::ffi()->new('uint8_t[' . max(1, $capacity) . ']');
        $out = Native::ffi()->new('size_t[1]');
        self::call('format_base', $single, FFI::addr($d), $buffer, $capacity, $out);
        return $out[0] === 0 ? '' : FFI::string($buffer, $out[0]);
    }

    private static function symbol(Unit $u, bool $single): string
    {
        $out = Native::ffi()->new('RmUnitsglueText');
        $in = Native::unitIn($u, $single);
        self::call('symbol_of', $single, FFI::addr($in), FFI::addr($out));
        return Native::textOut($out);
    }

    /** The symbol of a unit of the table. */
    public static function symbolOf(Unit $u): string
    {
        return self::symbol($u, false);
    }

    /** The symbol of a unit of the table, single precision. */
    public static function symbolOfF32(Unit $u): string
    {
        return self::symbol($u, true);
    }

    private static function unitOfText(string $name, string $text, bool $single): Unit
    {
        $out = Native::ffi()->new($single ? 'RmUnitsglueUnit_f32' : 'RmUnitsglueUnit');
        self::call($name, $single, Native::bytes($text), strlen($text), FFI::addr($out));
        return Native::unitOut($out);
    }

    /** The unit of a symbol, with or without a prefix. */
    public static function findUnit(string $symbol): Unit
    {
        return self::unitOfText('find_unit', $symbol, false);
    }

    /** The unit of a symbol, single precision. */
    public static function findUnitF32(string $symbol): Unit
    {
        return self::unitOfText('find_unit', $symbol, true);
    }

    /** The unit of a unit expression such as `kg*m/s^2`. */
    public static function parseUnit(string $text): Unit
    {
        return self::unitOfText('parse_unit', $text, false);
    }

    /** The unit of a unit expression, single precision. */
    public static function parseUnitF32(string $text): Unit
    {
        return self::unitOfText('parse_unit', $text, true);
    }

    private static function prefixOf(string $symbol, bool $single): Prefix
    {
        $out = Native::ffi()->new('RmUnitsgluePrefix');
        self::call('find_prefix', $single, Native::bytes($symbol), strlen($symbol), FFI::addr($out));
        return new Prefix(Native::textOut($out->symbol), Native::textOut($out->name), $out->exponent);
    }

    /** The prefix of a symbol, for example `k`. */
    public static function findPrefix(string $symbol): Prefix
    {
        return self::prefixOf($symbol, false);
    }

    /** The prefix of a symbol, single precision name. */
    public static function findPrefixF32(string $symbol): Prefix
    {
        return self::prefixOf($symbol, true);
    }

    private static function convertBetween(float $value, string $from, string $to, bool $single): float
    {
        $out = Native::ffi()->new($single ? 'float[1]' : 'double[1]');
        self::call(
            'convert_text',
            $single,
            $value,
            Native::bytes($from),
            strlen($from),
            Native::bytes($to),
            strlen($to),
            $out,
        );
        return (float) $out[0];
    }

    /** Convert `value` between two unit expressions. */
    public static function convertText(float $value, string $from, string $to): float
    {
        return self::convertBetween($value, $from, $to, false);
    }

    /** Convert `value` between two unit expressions, single precision. */
    public static function convertTextF32(float $value, string $from, string $to): float
    {
        return self::convertBetween($value, $from, $to, true);
    }

    /**
     * @return list<Argument>
     */
    private static function rows(string $krate, string $function, string $variant, bool $single): array
    {
        $type = $single ? 'RmUnitsglueArgument_f32' : 'RmUnitsglueArgument';
        $count = Native::ffi()->new('size_t[1]');
        for ($capacity = 1;; $capacity *= 2) {
            $buffer = Native::ffi()->new($type . '[' . $capacity . ']');
            try {
                self::call(
                    'arguments',
                    $single,
                    Native::bytes($krate),
                    strlen($krate),
                    Native::bytes($function),
                    strlen($function),
                    Native::bytes($variant),
                    strlen($variant),
                    $buffer,
                    $capacity,
                    $count,
                );
            } catch (UnitsGlueException $error) {
                if ($error->kind !== ErrorKind::INVALID_INPUT || $error->field !== 'buf_cap' || $capacity > 1 << 20) {
                    throw $error;
                }
                continue;
            }
            $rows = [];
            for ($i = 0; $i < $count[0]; $i++) {
                $rows[] = Native::argumentOut($buffer[$i]);
            }
            return $rows;
        }
    }

    /**
     * All argument rows of a function of another ricemath library.
     *
     * @return list<Argument>
     */
    public static function arguments(string $krate, string $function, string $variant): array
    {
        return self::rows($krate, $function, $variant, false);
    }

    /**
     * All argument rows, single precision units.
     *
     * @return list<Argument>
     */
    public static function argumentsF32(string $krate, string $function, string $variant): array
    {
        return self::rows($krate, $function, $variant, true);
    }

    private static function row(string $krate, string $function, string $variant, string $name, bool $single): Argument
    {
        $out = Native::ffi()->new($single ? 'RmUnitsglueArgument_f32' : 'RmUnitsglueArgument');
        self::call(
            'find_argument',
            $single,
            Native::bytes($krate),
            strlen($krate),
            Native::bytes($function),
            strlen($function),
            Native::bytes($variant),
            strlen($variant),
            Native::bytes($name),
            strlen($name),
            FFI::addr($out),
        );
        return Native::argumentOut($out);
    }

    /** One argument row of a function. */
    public static function findArgument(string $krate, string $function, string $variant, string $name): Argument
    {
        return self::row($krate, $function, $variant, $name, false);
    }

    /** One argument row of a function, single precision units. */
    public static function findArgumentF32(string $krate, string $function, string $variant, string $name): Argument
    {
        return self::row($krate, $function, $variant, $name, true);
    }

    private static function check(Argument $argument, Unit $unit, bool $single): Conversion
    {
        $keep = [];
        $row = Native::argumentIn($argument, $single, $keep);
        $in = Native::unitIn($unit, $single);
        $out = Native::ffi()->new('RmUnitsglueConversion');
        self::call('check_argument', $single, FFI::addr($row), FFI::addr($in), FFI::addr($out));
        return Native::conversionOut($out);
    }

    /** The conversion map from a unit to the unit of an argument row. */
    public static function checkArgument(Argument $argument, Unit $unit): Conversion
    {
        return self::check($argument, $unit, false);
    }

    /** The conversion map from a unit to the unit of an argument row, single precision. */
    public static function checkArgumentF32(Argument $argument, Unit $unit): Conversion
    {
        return self::check($argument, $unit, true);
    }

    /** The kind of an encoded C error code. */
    public static function errorKind(int $code): ErrorKind
    {
        return ErrorKind::ofCode(Native::ffi()->rm_unitsglue_error_kind($code));
    }

    /** The name of the kind of a code, as the C library writes it. */
    public static function errorKindName(int $code): string
    {
        return (string) Native::ffi()->rm_unitsglue_error_kind_name($code);
    }

    /** The version of the C library. */
    public static function version(): string
    {
        return (string) Native::ffi()->rm_unitsglue_version();
    }
}
