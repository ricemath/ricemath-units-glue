# Methods: convert

## convert

Converts one float value from unit `from` to unit `to`.

Equation: `y = (x - z) * r`, with `r = ratio` rounded (times `pi^pi` rounded when `pi != 0`) and `z = zero` rounded, both from `conversion`.

Steps in the code: `x` must be finite; `conversion(from, to)`; round `ratio` and `zero`; for `pi != 0` multiply the ratio by `pi^pi` and refuse a ratio that is not finite or below the smallest normal number; compute `y`; a result that is not finite gives `NoValue`. `DimensionMismatch` when the dimensions differ.

Source: the factors and zero points come from NIST SP 811; the text was not read. Listed as a gap.

## convert_exact

Converts an exact fraction.

Equation: `y = (x - zero) * ratio` in exact fractions.

Steps in the code: `conversion(from, to)`; a nonzero power of pi gives `NoValue`; the numerator `i128::MIN` is refused; `rational::sub` then `rational::mul`; overflow gives `NoValue`.

Source: as for `convert`. Listed as a gap.
