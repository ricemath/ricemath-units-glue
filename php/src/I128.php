<?php

declare(strict_types=1);

namespace RiceMath\UnitsGlue;

/** A signed 128-bit whole number as two 64-bit halves. `lo` holds the low 64 bits as an int bit pattern. */
final readonly class I128
{
    public function __construct(public int $lo, public int $hi)
    {
    }

    /** The number in decimal digits. */
    public function toDecimal(): string
    {
        $limbs = [$this->lo & 0xFFFFFFFF, ($this->lo >> 32) & 0xFFFFFFFF, $this->hi & 0xFFFFFFFF, ($this->hi >> 32) & 0xFFFFFFFF];
        $negative = $limbs[3] >= 0x80000000;
        if ($negative) {
            $carry = 1;
            foreach ($limbs as $i => $limb) {
                $sum = (~$limb & 0xFFFFFFFF) + $carry;
                $limbs[$i] = $sum & 0xFFFFFFFF;
                $carry = $sum >> 32;
            }
        }
        $digits = '';
        do {
            $rest = 0;
            for ($i = 3; $i >= 0; $i--) {
                $part = ($rest << 32) | $limbs[$i];
                $limbs[$i] = intdiv($part, 10);
                $rest = $part % 10;
            }
            $digits = (string) $rest . $digits;
        } while ($limbs[0] !== 0 || $limbs[1] !== 0 || $limbs[2] !== 0 || $limbs[3] !== 0);
        return ($negative ? '-' : '') . $digits;
    }
}
