<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

/** One failure: the kind and the fields of the C error detail. All fields are zero or empty when the library did not load. */
final class UnitsGlueException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly int $errorCode = 0,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
        public readonly string $field = '',
        public readonly string $reason = '',
    ) {
        $text = $kind->name;
        if ($field !== '') {
            $text .= ' (' . $field . ')';
        }
        if ($reason !== '') {
            $text .= ': ' . $reason;
        }
        parent::__construct($text, $errorCode);
    }
}
