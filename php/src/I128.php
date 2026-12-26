<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

/** A signed 128-bit integer as two 64-bit halves: the low half holds the bits of an unsigned number. */
final readonly class I128
{
    public function __construct(public int $lo, public int $hi)
    {
    }

    /** The value of a PHP integer. */
    public static function of(int $value): self
    {
        return new self($value, $value < 0 ? -1 : 0);
    }

    /** The decimal text of the value. */
    public function __toString(): string
    {
        $negative = $this->hi < 0;
        $lo = $this->lo;
        $hi = $this->hi;
        if ($negative) {
            $lo = ~$lo;
            $hi = ~$hi;
            $lo++;
            if ($lo === 0) {
                $hi++;
            }
        }
        $limbs = [$hi >> 32 & 0xFFFFFFFF, $hi & 0xFFFFFFFF, $lo >> 32 & 0xFFFFFFFF, $lo & 0xFFFFFFFF];
        $digits = '';
        while ($limbs !== [0, 0, 0, 0]) {
            $rest = 0;
            foreach ($limbs as $i => $limb) {
                $part = $rest * 4294967296 + $limb;
                $limbs[$i] = intdiv($part, 1000000000);
                $rest = $part % 1000000000;
            }
            $digits = ($limbs === [0, 0, 0, 0] ? (string) $rest : sprintf('%09d', $rest)) . $digits;
        }
        return ($negative ? '-' : '') . ($digits === '' ? '0' : $digits);
    }
}
