<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

use FFI;
use FFI\CData;

/** The loader of the C library and the copy of values to and from C structs. Not part of the public API. */
final class Native
{
    private static ?FFI $ffi = null;

    /** The file name of the C library on this platform. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_units_glue_capi.dylib',
            'Windows' => 'ricemath_units_glue_capi.dll',
            default => 'libricemath_units_glue_capi.so',
        };
    }

    /**
     * The places to try, in order: the environment value, the folder php/lib, the system search.
     *
     * @return list<string>
     */
    public static function candidates(?string $env, string $libFolder): array
    {
        $list = [];
        if ($env !== null && $env !== '') {
            $list[] = $env;
        }
        $list[] = rtrim($libFolder, '/\\') . DIRECTORY_SEPARATOR . self::fileName();
        $list[] = self::fileName();
        return $list;
    }

    /**
     * Open the first library of the list that loads.
     *
     * @param list<string> $candidates
     * @throws UnitsGlueException when no place works; the message names each place that was tried
     */
    public static function load(array $candidates): FFI
    {
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach ($candidates as $path) {
            try {
                return FFI::cdef($declarations, $path);
            } catch (\Throwable $error) {
                $tried[] = $path . ' (' . $error->getMessage() . ')';
            }
        }
        throw new UnitsGlueException(
            ErrorKind::LOAD_FAILED,
            reason: 'C library not found. Tried: ' . implode('; ', $tried)
                . '. Set RICEMATH_UNITS_GLUE_LIB to the full path of ' . self::fileName() . '.',
        );
    }

    /** The loaded C library; it loads at the first call. */
    public static function ffi(): FFI
    {
        if (self::$ffi === null) {
            $env = getenv('RICEMATH_UNITS_GLUE_LIB');
            self::$ffi = self::load(self::candidates($env === false ? null : $env, dirname(__DIR__) . '/lib'));
        }
        return self::$ffi;
    }

    /** A new error detail struct. */
    public static function detail(): CData
    {
        return self::ffi()->new('RmUnitsglueErrorDetail');
    }

    /** Throw the exception for a code that is not 0. */
    public static function check(int $code, CData $detail): void
    {
        if ($code === 0) {
            return;
        }
        throw new UnitsGlueException(
            ErrorKind::ofCode($code),
            $detail->code,
            $detail->set,
            $detail->expected,
            $detail->found,
            $detail->index,
            $detail->expected_value,
            $detail->found_value,
            FFI::string($detail->field),
            FFI::string($detail->reason),
        );
    }

    /** Copy the bytes of a PHP string into C memory; keep the result until the call ends. */
    public static function bytes(string $text): CData
    {
        $buffer = self::ffi()->new('uint8_t[' . max(1, strlen($text)) . ']');
        if ($text !== '') {
            FFI::memcpy($buffer, $text, strlen($text));
        }
        return $buffer;
    }

    /** Write a rational into a C struct. */
    private static function putRational(CData $to, Rational $r): void
    {
        $to->num->lo = $r->num->lo;
        $to->num->hi = $r->num->hi;
        $to->den->lo = $r->den->lo;
        $to->den->hi = $r->den->hi;
    }

    /** Write a fraction of two I128 fields. */
    private static function putPair(CData $num, CData $den, Rational $r): void
    {
        $num->lo = $r->num->lo;
        $num->hi = $r->num->hi;
        $den->lo = $r->den->lo;
        $den->hi = $r->den->hi;
    }

    /** A C unit struct for a unit. */
    public static function unitIn(Unit $u, bool $single): CData
    {
        $s = self::ffi()->new($single ? 'RmUnitsglueUnit_f32' : 'RmUnitsglueUnit');
        for ($i = 0; $i < 7; $i++) {
            $s->exponents[$i] = $u->exponents[$i];
        }
        $s->pi = $u->pi;
        self::putPair($s->factor_num, $s->factor_den, $u->factor);
        self::putPair($s->offset_num, $s->offset_den, $u->offset);
        $s->value = $u->value;
        return $s;
    }

    /** A unit from a C unit struct. */
    public static function unitOut(CData $s): Unit
    {
        $exponents = [];
        for ($i = 0; $i < 7; $i++) {
            $exponents[] = $s->exponents[$i];
        }
        return new Unit(
            $exponents,
            $s->pi,
            self::rationalFrom($s->factor_num, $s->factor_den),
            self::rationalFrom($s->offset_num, $s->offset_den),
            (float) $s->value,
        );
    }

    /** A rational from two I128 structs. */
    public static function rationalFrom(CData $num, CData $den): Rational
    {
        return new Rational(new I128($num->lo, $num->hi), new I128($den->lo, $den->hi));
    }

    /** A C rational struct for a rational. */
    public static function rationalIn(Rational $r): CData
    {
        $s = self::ffi()->new('RmUnitsglueRational');
        self::putRational($s, $r);
        return $s;
    }

    /** A rational from a C rational struct. */
    public static function rationalOut(CData $s): Rational
    {
        return self::rationalFrom($s->num, $s->den);
    }

    /** A conversion from a C conversion struct. */
    public static function conversionOut(CData $s): Conversion
    {
        return new Conversion(self::rationalOut($s->ratio), $s->pi, self::rationalOut($s->zero));
    }

    /** The text of a C text struct (pointer and length). */
    public static function textOut(CData $t): string
    {
        return $t->len === 0 ? '' : FFI::string($t->ptr, $t->len);
    }

    /**
     * Fill a C text struct from a PHP string.
     *
     * @param list<CData> $keep the buffers that must stay alive until the call ends
     */
    private static function putText(CData $to, string $text, array &$keep): void
    {
        $buffer = self::bytes($text);
        $keep[] = $buffer;
        $to->ptr = FFI::cast('uint8_t*', $buffer);
        $to->len = strlen($text);
    }

    /**
     * A C argument row for an argument.
     *
     * @param list<CData> $keep the buffers that must stay alive until the call ends
     */
    public static function argumentIn(Argument $a, bool $single, array &$keep): CData
    {
        $s = self::ffi()->new($single ? 'RmUnitsglueArgument_f32' : 'RmUnitsglueArgument');
        self::putText($s->krate, $a->krate, $keep);
        self::putText($s->function, $a->function, $keep);
        self::putText($s->variant, $a->variant, $keep);
        self::putText($s->name, $a->name, $keep);
        self::putText($s->stated, $a->stated, $keep);
        self::putText($s->expression, $a->expression, $keep);
        $s->role = $a->role;
        $unit = self::unitIn($a->unit, $single);
        FFI::memcpy(FFI::addr($s->unit), FFI::addr($unit), FFI::sizeof($unit));
        return $s;
    }

    /** An argument from a C argument row. */
    public static function argumentOut(CData $s): Argument
    {
        return new Argument(
            self::textOut($s->krate),
            self::textOut($s->function),
            self::textOut($s->variant),
            self::textOut($s->name),
            self::textOut($s->stated),
            self::textOut($s->expression),
            $s->role,
            self::unitOut($s->unit),
        );
    }
}
