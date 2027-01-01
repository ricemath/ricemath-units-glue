# MATLAB and Octave units glue

The [MATLAB user page](../docs/matlab.md) describes installation, unit values, scalar
functions and examples. The functions call the C library through one MEX gateway.

## Table conversion

`ricemath_unitsglue_convert_table(values, from, to)` takes a full real double array, a cell
array with one unit text per value, and one target unit text. It returns a struct with
`values` and `status` arrays of the input shape, `converted`, `failed`, `first_failed` and
`dimension`. A failed row has NaN in `values` and its C error code in `status`. Other rows
still convert. `first_failed` is zero-based, with NaN when no row failed. A whole-call
error raises a `ricemath:unitsglue` error.

## Summary merge

`ricemath_unitsglue_merge_statistics(into, other)` merges summaries, limits and histograms
from two calls into a new struct. The inputs stay unchanged. Both must use the same limits
and histogram. The [bulk tests](tests/test_bulk_statistics.m) check this against a joined call.
