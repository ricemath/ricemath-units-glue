<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

/** Loads the C library one time. Order: RICEMATH_UNITS_GLUE_LIB, then php/lib/, then the system search. */
final class Library
{
    private static ?\FFI $ffi = null;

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
     * The names to try, in order.
     *
     * @return list<string>
     */
    public static function candidates(?string $environment, string $folder): array
    {
        $list = [];
        if ($environment !== null && $environment !== '') {
            $list[] = $environment;
        }
        $list[] = rtrim($folder, '/\\') . DIRECTORY_SEPARATOR . self::fileName();
        $list[] = self::fileName();
        return $list;
    }

    /** The C text of the declarations: the file `declarations.h` of this package. */
    public static function declarations(): string
    {
        $text = file_get_contents(__DIR__ . '/declarations.h');
        if ($text === false) {
            throw new UnitsGlueException(ErrorKind::LOAD_FAILED, reason: 'declarations.h cannot be read');
        }
        return $text;
    }

    /**
     * Load the first candidate that opens; the exception lists each name that was tried.
     *
     * @param list<string> $candidates
     */
    public static function open(array $candidates): \FFI
    {
        $failures = [];
        foreach ($candidates as $name) {
            if ($name !== basename($name) && !is_file($name)) {
                $failures[] = $name . ': no such file';
                continue;
            }
            try {
                return \FFI::cdef(self::declarations(), $name);
            } catch (\FFI\Exception $error) {
                $failures[] = $name . ': ' . $error->getMessage();
            }
        }
        throw new UnitsGlueException(
            ErrorKind::LOAD_FAILED,
            field: 'RICEMATH_UNITS_GLUE_LIB',
            reason: 'library not loaded; tried ' . implode('; ', $failures),
        );
    }

    /** The loaded library: a preloaded scope, or the first candidate that opens. */
    public static function ffi(): \FFI
    {
        if (self::$ffi === null) {
            try {
                self::$ffi = \FFI::scope('ricemath_units_glue');
            } catch (\FFI\Exception) {
                $environment = getenv('RICEMATH_UNITS_GLUE_LIB');
                self::$ffi = self::open(self::candidates($environment === false ? null : $environment, dirname(__DIR__) . '/lib'));
            }
        }
        return self::$ffi;
    }
}
