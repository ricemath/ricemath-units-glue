<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

/** An exact fraction. Numerator and denominator fit signed 128-bit whole numbers. */
final readonly class Rational
{
    public function __construct(public I128 $num, public I128 $den)
    {
    }

    /** A fraction of two PHP ints. */
    public static function of(int $num, int $den = 1): self
    {
        return new self(new I128($num, $num < 0 ? -1 : 0), new I128($den, $den < 0 ? -1 : 0));
    }

    /** The fraction as text, for example `1/3`. */
    public function toString(): string
    {
        return $this->num->toDecimal() . '/' . $this->den->toDecimal();
    }
}
