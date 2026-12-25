<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

/** An SI prefix: its symbol, its name and its power of ten. */
final readonly class Prefix
{
    public function __construct(public string $symbol, public string $name, public int $exponent)
    {
    }
}
