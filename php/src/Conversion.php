<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

/** A conversion map `(v - zero) * ratio * pi^pi`. */
final readonly class Conversion
{
    public function __construct(public Rational $ratio, public int $pi, public Rational $zero)
    {
    }
}
