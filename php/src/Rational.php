<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

/** An exact fraction. */
final readonly class Rational
{
    public function __construct(public I128 $num, public I128 $den)
    {
    }

    /** The fraction `num / den` of two PHP integers. */
    public static function of(int $num, int $den = 1): self
    {
        return new self(I128::of($num), I128::of($den));
    }

    /** The text `num/den`. */
    public function __toString(): string
    {
        return $this->num . '/' . $this->den;
    }
}
