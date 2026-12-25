<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

/** A rejected call. It holds the kind and the fields of the C error detail. */
final class UnitsGlueException extends \RuntimeException
{
    /**
     * @param ErrorKind $kind the kind of the error
     * @param int $detailCode the encoded C code
     * @param int $set the bits of the number fields that are set: 1 expected, 2 found, 4 index, 8 expectedValue, 16 foundValue
     * @param int $expected the expected count (an unsigned 64-bit value stored in an int)
     * @param int $found the found count (an unsigned 64-bit value stored in an int)
     * @param int $index the position (an unsigned 64-bit value stored in an int)
     * @param string $field the name of the C parameter that failed, or an empty string
     * @param string $reason the reason from the C library, or an empty string
     */
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly int $detailCode = 0,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
        public readonly string $field = '',
        public readonly string $reason = '',
    ) {
        $text = $kind->name . ' (code ' . $detailCode . ')';
        if ($field !== '') {
            $text .= ', field ' . $field;
        }
        if ($reason !== '') {
            $text .= ': ' . $reason;
        }
        parent::__construct($text, $detailCode);
    }
}
