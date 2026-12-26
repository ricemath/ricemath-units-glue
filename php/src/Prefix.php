<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

/** A prefix of the table: symbol, name and power of ten. */
final readonly class Prefix
{
    public function __construct(public string $symbol, public string $name, public int $exponent)
    {
    }
}
