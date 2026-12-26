# Methods: unit

A `Unit` holds a dimension, an exact factor `f`, a power of pi `p` (so the size is `f pi^p`), an offset for an affine unit, and the cached float value.

## Unit::new

**Definition.** Builds a linear unit (offset 0). The factor must be greater than 0 (`InvalidInput`); the float value `f pi^p` is computed with `factor_value` and a value that is not finite, or a `|p|` above 4, gives `NoValue`.

## Unit::dimension

**Definition.** The accessors `dimension`, `factor`, `pi`, `offset`, `value` and `is_affine` return the stored fields; `is_affine` is true when the offset is not 0. No calculation, no failure.

## Conversion::ratio

**Definition.** The accessors `ratio`, `pi` and `zero` return the three stored fields of a conversion: the exact factor ratio, the power of pi and the exact zero point (see `conversion`). No calculation, no failure.
