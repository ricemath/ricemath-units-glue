<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

use FFI\CData;

/** Static functions over the C library. A unit with `single` set uses the single precision form of the C function. */
final class UnitsGlue
{
    private const TEXT_LIMIT = 1 << 20;

    private function __construct()
    {
    }

    // The unit-based functions.

    /** The product `a * b` of two linear units. */
    public static function product(Unit $a, Unit $b): Unit
    {
        return self::binaryUnit('product', $a, $b);
    }

    /** The quotient `a / b` of two linear units. */
    public static function quotient(Unit $a, Unit $b): Unit
    {
        return self::binaryUnit('quotient', $a, $b);
    }

    /** The power `u ^ k` of a linear unit. */
    public static function power(Unit $u, int $k): Unit
    {
        return self::integerUnit('power', $u, $k);
    }

    /** The root of order `n` of a linear unit. */
    public static function root(Unit $u, int $n): Unit
    {
        return self::integerUnit('root', $u, $n);
    }

    /** The value of the factor of a unit. */
    public static function factorValue(Unit $u): float
    {
        $out = self::ffi()->new($u->single ? 'float' : 'double');
        $in = self::unit($u);
        self::call('factor_value' . self::suffix($u->single), \FFI::addr($in), \FFI::addr($out));
        return $out->cdata;
    }

    /** The conversion map from one unit to another. */
    public static function conversion(Unit $from, Unit $to): Conversion
    {
        $out = self::ffi()->new('RmUnitsglueConversion');
        [$a, $b] = [self::unit($from), self::unit($to)];
        self::call('conversion' . self::suffix($from->single), \FFI::addr($a), \FFI::addr($b), \FFI::addr($out));
        return self::decodeConversion($out);
    }

    /** Converts `value` from one unit to another. */
    public static function convert(float $value, Unit $from, Unit $to): float
    {
        $out = self::ffi()->new($from->single ? 'float' : 'double');
        [$a, $b] = [self::unit($from), self::unit($to)];
        self::call('convert' . self::suffix($from->single), $value, \FFI::addr($a), \FFI::addr($b), \FFI::addr($out));
        return $out->cdata;
    }

    /**
     * Converts a list of numbers from one unit to another: all numbers change or an error is thrown.
     *
     * @param list<float> $values
     * @return list<float>
     */
    public static function convertSlice(array $values, Unit $from, Unit $to): array
    {
        $result = [];
        foreach ($values as $value) {
            $result[] = self::convert($value, $from, $to);
        }
        return $result;
    }

    /** Converts an exact fraction from one unit to another. */
    public static function convertExact(Rational $value, Unit $from, Unit $to): Rational
    {
        $out = self::ffi()->new('RmUnitsglueRational');
        [$v, $a, $b] = [self::rationalIn($value), self::unit($from), self::unit($to)];
        self::call('convert_exact' . self::suffix($from->single), \FFI::addr($v), \FFI::addr($a), \FFI::addr($b), \FFI::addr($out));
        return self::rationalOut($out);
    }

    /** The symbol of a unit of the table. */
    public static function symbolOf(Unit $u): string
    {
        $out = self::ffi()->new('RmUnitsglueText');
        $in = self::unit($u);
        self::call('symbol_of' . self::suffix($u->single), \FFI::addr($in), \FFI::addr($out));
        return self::textOut($out);
    }

    /** The conversion map from a unit to the unit of an argument row. */
    public static function checkArgument(Argument $argument, Unit $unit): Conversion
    {
        $single = $argument->unit->single;
        $row = self::argumentIn($argument);
        $out = self::ffi()->new('RmUnitsglueConversion');
        $in = self::unit($unit);
        self::call('check_argument' . self::suffix($single), \FFI::addr($row), \FFI::addr($in), \FFI::addr($out));
        return self::decodeConversion($out);
    }

    // The text-based functions: each has a form with the suffix F32 for single precision.

    /**
     * The base form of 7 exponents, in at most `capacity` bytes.
     *
     * @param list<int> $d
     */
    public static function formatBase(array $d, int $capacity): string
    {
        return self::formatBaseWith($d, $capacity, false);
    }

    /**
     * The base form of 7 exponents, single precision form of the C function.
     *
     * @param list<int> $d
     */
    public static function formatBaseF32(array $d, int $capacity): string
    {
        return self::formatBaseWith($d, $capacity, true);
    }

    /** The unit of a symbol, with or without a prefix. */
    public static function findUnit(string $symbol): Unit
    {
        return self::textUnit('find_unit', $symbol, false);
    }

    /** The unit of a symbol, single precision form. */
    public static function findUnitF32(string $symbol): Unit
    {
        return self::textUnit('find_unit', $symbol, true);
    }

    /** The unit of a unit expression such as `kg*m/s^2`. */
    public static function parseUnit(string $text): Unit
    {
        return self::textUnit('parse_unit', $text, false);
    }

    /** The unit of a unit expression, single precision form. */
    public static function parseUnitF32(string $text): Unit
    {
        return self::textUnit('parse_unit', $text, true);
    }

    /** The prefix of a symbol. */
    public static function findPrefix(string $symbol): Prefix
    {
        return self::prefixWith($symbol, false);
    }

    /** The prefix of a symbol, single precision form. */
    public static function findPrefixF32(string $symbol): Prefix
    {
        return self::prefixWith($symbol, true);
    }

    /** Converts `value` between two unit expressions. */
    public static function convertText(float $value, string $from, string $to): float
    {
        return self::convertTextWith($value, $from, $to, false);
    }

    /** Converts `value` between two unit expressions, single precision form. */
    public static function convertTextF32(float $value, string $from, string $to): float
    {
        return self::convertTextWith($value, $from, $to, true);
    }

    /**
     * The argument rows of a function of another ricemath library.
     *
     * @return list<Argument>
     */
    public static function arguments(string $krate, string $function, string $variant = ''): array
    {
        return self::argumentsWith($krate, $function, $variant, false);
    }

    /**
     * The argument rows of a function, single precision form.
     *
     * @return list<Argument>
     */
    public static function argumentsF32(string $krate, string $function, string $variant = ''): array
    {
        return self::argumentsWith($krate, $function, $variant, true);
    }

    /** One argument row of a function. */
    public static function findArgument(string $krate, string $function, string $variant, string $name): Argument
    {
        return self::findArgumentWith($krate, $function, $variant, $name, false);
    }

    /** One argument row of a function, single precision form. */
    public static function findArgumentF32(string $krate, string $function, string $variant, string $name): Argument
    {
        return self::findArgumentWith($krate, $function, $variant, $name, true);
    }

    // The fixed functions.

    /** The kind of a C error code. */
    public static function errorKind(int $code): ErrorKind
    {
        return ErrorKind::ofCode(self::ffi()->rm_unitsglue_error_kind($code));
    }

    /** The name of the kind of a C error code. */
    public static function errorKindName(int $code): string
    {
        return self::ffi()->rm_unitsglue_error_kind_name($code);
    }

    /** The version of the C library. */
    public static function version(): string
    {
        return self::ffi()->rm_unitsglue_version();
    }

    // Private helpers.

    private static function ffi(): \FFI
    {
        return Library::ffi();
    }

    private static function suffix(bool $single): string
    {
        return $single ? '_f32' : '';
    }

    private static function typeName(string $type, bool $single): string
    {
        return 'RmUnitsglue' . $type . ($single ? '_f32' : '');
    }

    /** Call a C function; the detail is the last argument. */
    private static function call(string $name, mixed ...$arguments): void
    {
        $ffi = self::ffi();
        $detail = $ffi->new('RmUnitsglueErrorDetail');
        $function = 'rm_unitsglue_' . $name;
        $code = $ffi->$function(...$arguments, ...[\FFI::addr($detail)]);
        if ($code !== 0) {
            throw new UnitsGlueException(
                ErrorKind::ofCode($code),
                $code,
                $detail->set,
                $detail->expected,
                $detail->found,
                $detail->index,
                $detail->expected_value,
                $detail->found_value,
                \FFI::string($detail->field),
                \FFI::string($detail->reason),
            );
        }
    }

    private static function binaryUnit(string $name, Unit $a, Unit $b): Unit
    {
        $out = self::ffi()->new(self::typeName('Unit', $a->single));
        [$x, $y] = [self::unit($a), self::unit($b)];
        self::call($name . self::suffix($a->single), \FFI::addr($x), \FFI::addr($y), \FFI::addr($out));
        return self::unitOut($out, $a->single);
    }

    private static function integerUnit(string $name, Unit $u, int $k): Unit
    {
        $out = self::ffi()->new(self::typeName('Unit', $u->single));
        $in = self::unit($u);
        self::call($name . self::suffix($u->single), \FFI::addr($in), $k, \FFI::addr($out));
        return self::unitOut($out, $u->single);
    }

    /** Make a C unit that holds the PHP unit. The caller keeps it alive while a pointer to it is in use. */
    private static function unit(Unit $u): CData
    {
        $c = self::ffi()->new(self::typeName('Unit', $u->single));
        for ($i = 0; $i < 7; $i++) {
            $c->exponents[$i] = $u->exponents[$i];
        }
        $c->pi = $u->pi;
        self::i128In($c->factor_num, $u->factor->num);
        self::i128In($c->factor_den, $u->factor->den);
        self::i128In($c->offset_num, $u->offset->num);
        self::i128In($c->offset_den, $u->offset->den);
        $c->value = $u->value;
        return $c;
    }

    private static function unitOut(CData $c, bool $single): Unit
    {
        $exponents = [];
        for ($i = 0; $i < 7; $i++) {
            $exponents[] = $c->exponents[$i];
        }
        return new Unit(
            $exponents,
            $c->pi,
            new Rational(self::i128Out($c->factor_num), self::i128Out($c->factor_den)),
            new Rational(self::i128Out($c->offset_num), self::i128Out($c->offset_den)),
            $c->value,
            $single,
        );
    }

    private static function i128In(CData $c, I128 $v): void
    {
        $c->lo = $v->lo;
        $c->hi = $v->hi;
    }

    private static function i128Out(CData $c): I128
    {
        return new I128($c->lo, $c->hi);
    }

    private static function rationalIn(Rational $r): CData
    {
        $c = self::ffi()->new('RmUnitsglueRational');
        self::i128In($c->num, $r->num);
        self::i128In($c->den, $r->den);
        return $c;
    }

    private static function rationalOut(CData $c): Rational
    {
        return new Rational(self::i128Out($c->num), self::i128Out($c->den));
    }

    private static function decodeConversion(CData $c): Conversion
    {
        return new Conversion(self::rationalOut($c->ratio), $c->pi, self::rationalOut($c->zero));
    }

    private static function textOut(CData $t): string
    {
        return $t->len === 0 ? '' : \FFI::string($t->ptr, $t->len);
    }

    /** Copy a PHP string to a C byte buffer that is at least one byte long. */
    private static function bytes(string $text): CData
    {
        $length = strlen($text);
        $buffer = self::ffi()->new('uint8_t[' . max($length, 1) . ']');
        if ($length > 0) {
            \FFI::memcpy($buffer, $text, $length);
        }
        return $buffer;
    }

    /** @param list<int> $d */
    private static function formatBaseWith(array $d, int $capacity, bool $single): string
    {
        if (count($d) !== 7 || $capacity < 0 || $capacity > self::TEXT_LIMIT) {
            throw new \InvalidArgumentException('formatBase needs 7 exponents and a capacity from 0 to ' . self::TEXT_LIMIT);
        }
        $ffi = self::ffi();
        $exponents = $ffi->new('int32_t[7]');
        for ($i = 0; $i < 7; $i++) {
            $exponents[$i] = $d[$i];
        }
        $buffer = $ffi->new('uint8_t[' . max($capacity, 1) . ']');
        $out = $ffi->new('size_t');
        self::call('format_base' . self::suffix($single), \FFI::addr($exponents), $buffer, $capacity, \FFI::addr($out));
        return $out->cdata === 0 ? '' : \FFI::string($buffer, $out->cdata);
    }

    private static function textUnit(string $name, string $text, bool $single): Unit
    {
        $out = self::ffi()->new(self::typeName('Unit', $single));
        self::call($name . self::suffix($single), self::bytes($text), strlen($text), \FFI::addr($out));
        return self::unitOut($out, $single);
    }

    private static function prefixWith(string $symbol, bool $single): Prefix
    {
        $out = self::ffi()->new('RmUnitsgluePrefix');
        self::call('find_prefix' . self::suffix($single), self::bytes($symbol), strlen($symbol), \FFI::addr($out));
        return new Prefix(self::textOut($out->symbol), self::textOut($out->name), $out->exponent);
    }

    private static function convertTextWith(float $value, string $from, string $to, bool $single): float
    {
        $out = self::ffi()->new($single ? 'float' : 'double');
        self::call('convert_text' . self::suffix($single), $value, self::bytes($from), strlen($from), self::bytes($to), strlen($to), \FFI::addr($out));
        return $out->cdata;
    }

    private static function argumentOut(CData $c, bool $single): Argument
    {
        return new Argument(
            self::textOut($c->krate),
            self::textOut($c->function),
            self::textOut($c->variant),
            self::textOut($c->name),
            self::textOut($c->stated),
            self::textOut($c->expression),
            $c->role,
            self::unitOut($c->unit, $single),
        );
    }

    /** Make a C argument row. The text fields are empty: the C function reads only the unit. */
    private static function argumentIn(Argument $argument): CData
    {
        $single = $argument->unit->single;
        $c = self::ffi()->new(self::typeName('Argument', $single));
        $c->role = $argument->role;
        $unit = self::unit($argument->unit);
        \FFI::memcpy(\FFI::addr($c->unit), \FFI::addr($unit), \FFI::sizeof($unit));
        return $c;
    }

    /** @return list<Argument> */
    private static function argumentsWith(string $krate, string $function, string $variant, bool $single): array
    {
        $ffi = self::ffi();
        $capacity = 1;
        while (true) {
            $buffer = $ffi->new(self::typeName('Argument', $single) . '[' . $capacity . ']');
            $count = $ffi->new('size_t');
            try {
                self::call(
                    'arguments' . self::suffix($single),
                    self::bytes($krate),
                    strlen($krate),
                    self::bytes($function),
                    strlen($function),
                    self::bytes($variant),
                    strlen($variant),
                    $buffer,
                    $capacity,
                    \FFI::addr($count),
                );
            } catch (UnitsGlueException $error) {
                if ($error->kind !== ErrorKind::INVALID_INPUT || $error->field !== 'buf_cap') {
                    throw $error;
                }
                $capacity *= 2;
                continue;
            }
            $rows = [];
            for ($i = 0; $i < $count->cdata; $i++) {
                $rows[] = self::argumentOut($buffer[$i], $single);
            }
            return $rows;
        }
    }

    private static function findArgumentWith(string $krate, string $function, string $variant, string $name, bool $single): Argument
    {
        $out = self::ffi()->new(self::typeName('Argument', $single));
        self::call(
            'find_argument' . self::suffix($single),
            self::bytes($krate),
            strlen($krate),
            self::bytes($function),
            strlen($function),
            self::bytes($variant),
            strlen($variant),
            self::bytes($name),
            strlen($name),
            \FFI::addr($out),
        );
        return self::argumentOut($out, $single);
    }
}
