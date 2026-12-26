# Methods: format

## format_base

Writes a dimension as text such as `kg*m^2*s^-2`, into a caller buffer, with no allocation.

**Definition.** For each base unit in the order of `BASE_UNITS` whose exponent is not 0, write the symbol; when the exponent is not 1 write `^` and the exponent in decimal (with `-` when negative). Join the parts with `*`. A dimensionless value is written `1`.

Steps in the code: first count the bytes needed; a buffer that is too short gives `InvalidInput` (`buf`); then write the bytes; the exponent digits are made by repeated division by 10.

## symbol_of

Finds the symbol of a unit that is in the table.

Steps in the code: a linear search of `UNITS` for the first row whose unit equals `u` (dimension, factor, pi power and offset); no row gives `InvalidInput` (`u`).

Source: the symbols of the table come from the SI Brochure and NIST SP 811; neither text was read. Listed as a gap.
