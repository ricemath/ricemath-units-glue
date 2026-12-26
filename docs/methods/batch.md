# Methods: batch

## Converter::ratio

The accessors `ratio` and `zero` of a `Converter` return the two stored floats of the map `y = (x - zero) * ratio`.

**Definition.** `ratio` is the factor ratio of the conversion rounded to the float type, times `pi^pi` when `pi != 0`; `zero` is the exact zero point rounded to the float type. Both are fixed by `converter`. The accessors do no calculation and cannot fail.

## Converter::apply

Applies the map to one value.

Equation: `y = (x - zero) * ratio`.

Steps in the code: `x` must be finite (`InvalidInput`); compute `(x - zero) * ratio` in the float type; a result that is not finite gives `NoValue`.

**Derivation.** A conversion between units with factors `f_from`, `f_to` and offsets is the affine map `x_to = (x_from + o_from) f_from / f_to - o_to`; written as `(x - zero) * ratio` with `zero = o_to f_to / f_from - o_from` it is the same map (see `conversion`). The subtraction comes first so that a value at the zero point gives exactly 0.

## converter

Builds a `Converter` for the pair `from`, `to`.

Steps in the code: `conversion(from, to)`; the ratio fraction rounded to the float type; for `pi != 0` multiply by `pi^pi` and refuse a ratio that is not finite or below the smallest normal number; round the zero point. Any rounding failure is `NoValue`. Errors of `conversion` pass through.

Source: as for `conversion`; NIST SP 811 was not read; the function is listed as a gap.

## convert_slice

Converts a slice in place with one `Converter`. Same method as `converter` and `Converter::apply`.

Steps in the code: all values must be finite (`InvalidInput`); build the converter; first apply it to each value without storing (so that an error leaves the slice unchanged); then store `(v - zero) * ratio` for each value.
