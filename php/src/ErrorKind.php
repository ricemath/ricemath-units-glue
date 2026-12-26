<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

/** The kind of an error: the low byte of a C error code, or LOAD_FAILED when the library did not load. */
enum ErrorKind: int
{
    case OK = 0;
    case INVALID_INPUT = 1;
    case SYNTAX = 2;
    case UNKNOWN_UNIT = 3;
    case PREFIX_NOT_ALLOWED = 4;
    case AFFINE_IN_COMPOUND = 5;
    case DIMENSION_MISMATCH = 6;
    case NO_VALUE = 7;
    case NULL_POINTER = 8;
    case PANIC = 9;
    case UNKNOWN_ERROR = 10;
    case LOAD_FAILED = 255;

    /** The kind of a C error code (`code & 255`); a number that this library does not know gives UNKNOWN_ERROR. */
    public static function ofCode(int $code): self
    {
        return self::tryFrom($code & 255) ?? self::UNKNOWN_ERROR;
    }
}
