<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

/**
 * A unit: the exponents of kg, m, s, A, K, mol and cd, a power of pi, an exact factor and offset, and the
 * factor as a float. A result of an `F32` function holds a float that is a single precision value.
 */
final readonly class Unit
{
    /** @param list<int> $exponents the 7 exponents, in the order kg, m, s, A, K, mol, cd */
    public function __construct(
        public array $exponents,
        public int $pi,
        public Rational $factor,
        public Rational $offset,
        public float $value,
    ) {
    }
}
