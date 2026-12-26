<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

/** A unit: seven base exponents, a power of pi, an exact factor and offset, and a number value. `single` marks the single precision form. */
final readonly class Unit
{
    /** @param list<int> $exponents the seven base exponents */
    public function __construct(
        public array $exponents,
        public int $pi,
        public Rational $factor,
        public Rational $offset,
        public float $value,
        public bool $single = false,
    ) {
        if (count($exponents) !== 7) {
            throw new \InvalidArgumentException('A unit has 7 exponents');
        }
    }
}
