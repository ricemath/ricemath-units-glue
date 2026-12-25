<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

/** An argument row of the signature table of another ricemath library. Role 0 is an input, role 1 an output. */
final readonly class Argument
{
    public function __construct(
        public string $krate,
        public string $function,
        public string $variant,
        public string $name,
        public string $stated,
        public string $expression,
        public int $role,
        public Unit $unit,
    ) {
    }
}
