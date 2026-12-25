<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

/** The kind of an error. The values 0 to 10 are the kinds of the C library; LOAD_FAILED is only for the loader. */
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
    case LOAD_FAILED = 1000;

    /** The kind of an encoded C error code (code & 255). A kind that this package does not know gives UNKNOWN_ERROR. */
    public static function ofCode(int $code): self
    {
        return self::tryFrom($code & 255) ?? self::UNKNOWN_ERROR;
    }
}
