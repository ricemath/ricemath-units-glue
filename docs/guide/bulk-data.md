# Convert a whole column with one call

A bulk call runs one function on many rows. Use it when you have a column of numbers, for example
a column of feet that you want in metres. One call is much faster than a loop of single calls:
see [the benchmarks](../benchmarks.md).

A unit is a fixed choice, so the bulk call takes a unit as its index in `UNITS`, written as a
real number. Find the index one time, outside the loop.

A bulk call has no formula of its own. Each row uses the plain function, so each row gives the
bits of the plain call. The sources of each plain function are in the "Sources" line of that
function in [the function list](../pages/functions.md): see
[`convert`](../pages/functions.md#convert), [`convert_u`](../pages/functions.md#convert_u) and
[`factor_value`](../pages/functions.md#factor_value).

## One column

```rust
use ricemath_units_glue::{UNITS, bulk::call_batch};
let at = |s: &str| {
    f64::from(u32::try_from(UNITS.iter().position(|u| u.symbol == s).unwrap()).unwrap())
};
let feet = [0.0, 1.0, 10.0];
let mut metres = [0.0; 3];
let mut status = [0_i32; 3];
// Function 0 is convert: inputs value, from, to.
call_batch(
    0,
    &[&feet, &[at("ft")], &[at("m")]],
    &mut [&mut metres],
    &mut status,
)
.unwrap();
assert_eq!(status, [0, 0, 0]);
assert_eq!(metres[2], 3.048);
```

## One constant input

An input of length 1 is used for every row. Above, `from` and `to` have length 1.

## Failed rows

A bad row does not stop the call. Its result is NaN and its status is not 0. The other rows are
correct.

```rust
use ricemath_units_glue::{UNITS, bulk::call_batch};
let at = |s: &str| {
    f64::from(u32::try_from(UNITS.iter().position(|u| u.symbol == s).unwrap()).unwrap())
};
let values = [1.0, f64::NAN, 2.0];
let mut out = [0.0; 3];
let mut status = [0_i32; 3];
call_batch(
    0,
    &[&values, &[at("ft")], &[at("m")]],
    &mut [&mut out],
    &mut status,
)
.unwrap();
assert!(out[1].is_nan() && status[1] != 0);
assert_eq!(status[0], 0);
```

## Chunks of a large file

Read the file in parts and call one time for each part. The results are the same as one call.

```rust
use ricemath_units_glue::{UNITS, bulk::call_batch};
let at = |s: &str| {
    f64::from(u32::try_from(UNITS.iter().position(|u| u.symbol == s).unwrap()).unwrap())
};
let all: [f64; 10] = core::array::from_fn(|i| f64::from(u32::try_from(i).unwrap()));
let mut out = [0.0; 10];
let mut status = [0_i32; 10];
for (v, (o, s)) in all
    .chunks(4)
    .zip(out.chunks_mut(4).zip(status.chunks_mut(4)))
{
    call_batch(0, &[v, &[at("ft")], &[at("m")]], &mut [o], s).unwrap();
}
assert!(status.iter().all(|s| *s == 0));
```

## Statistics in the same call (Rust)

When you want only an answer about the results, `call_batch_stats` gives it in the same pass, and the
result column need not be stored. The statistics describe the results of the formula, not the
uncertainty of the inputs. A failed row is counted and left out. A percentile from a histogram is a
range between two bin edges. Give `first_row` for each chunk of a file, so that the rows are the rows of
the whole file; use `merge_statistics` to join the parts of separate threads.

```rust
use ricemath_units_glue::bulk::{BulkStatistics, RunningSummary, call_batch_stats};
let mut sum = RunningSummary::new();
let mut stats = [Some(BulkStatistics { summary: Some(&mut sum), ..Default::default() })];
call_batch_stats(0, &[&[1.0, f64::NAN, 3.0], &[0.0], &[0.0]], None, None, 3, 0, &mut stats).unwrap();
assert_eq!((sum.count(), sum.failed()), (2, 1));
```

## Statistics in the same call (Python)

`call_array` and `call_batch` take the optional keywords `summary=True`, `limits=[...]`,
`histogram=(low, high, bins)`, `groups=...` (the group number of each row of the whole file) and
`values=False` (statistics only; no result array is made). The library does the counting in the same
pass, never a Python loop. Each result column has a `ColumnStatistics` object with the fields
`summary`, `limits`, `histogram` and `groups`, and the method `merge`. The statistics describe the
results of the formula, not the uncertainty of the inputs. A failed row is counted and left out. A
percentile from a histogram is a range between two bin edges. Give `first_row` and pass `stats=` back
for each chunk of a file, so that the rows are the rows of the whole file; use `merge` to join the
parts of separate threads. With no such keyword the return value is the same as before.

```python
import numpy as np
import pyrmathunitsglue as glue

column = [np.array([1.0, np.nan, 3.0]), np.array([0.0]), np.array([0.0])]
_, _, (stats,) = glue.call_array("convert", column, summary=True, values=False)
assert (stats.summary.count, stats.summary.failed) == (2, 1)
```

## Statistics in the same call (C)

In C, `rm_unitsglue_call_batch_stats` takes `first_row` and an array with one pointer to an
`RmUnitsglueStats` for each result column; NULL means none. The first field of the structure is its
own size (`sizeof`), so that it can grow later; a size that is not valid gives -6. Make each summary
with `rm_unitsglue_summary_init`, read it with `rm_unitsglue_summary_count`, `_failed`, `_mean`,
`_std_dev`, `_min` and `_max`, and join the structures of separate threads with
`rm_unitsglue_stats_merge`. The statistics describe the results of the formula, not the uncertainty
of the inputs. A failed row is counted and left out. A percentile from a histogram is a range between
two bin edges. With a NULL `stats` the result bits are those of `rm_unitsglue_call_batch`. The result
column can be NULL when only the statistics are wanted.

## Statistics in the same call (R, MATLAB and Fortran)

These three languages take the statistics as optional or named arguments of the present bulk call.
The library does the counting in the same pass, never a loop of the language. The statistics
describe the results of the formula, not the uncertainty of the inputs. A failed row is counted and
left out of the mean, the limits and the histogram. With no such argument the call is the same as
before. Groups are not offered in these languages (use the C or Python call for them).

- R: `call_batch(name, inputs, summary = TRUE, limits = c(...), histogram = c(low, high, bins),
  first_row = 0)`. The list has `statistics`, one `unitsglue_statistics` for each result column, with
  the named fields `count`, `failed`, `mean`, `std_dev`, `min_row`, `min_value`, `max_row`,
  `max_value`, `limit_counts` and `histogram`. Join two with `merge_statistics(a, b)`.
- MATLAB and Octave: `[results, status, statistics] = ricemath_unitsglue_call_batch(name, in1, ...,
  'Summary', true, 'Limits', [a b], 'Histogram', [low high bins], 'FirstRow', k)`. The third output is a
  cell with one struct for each result, with the same field names. Join two with
  `ricemath_unitsglue_merge_statistics(a, b)`.
- Fortran: the optional arguments `stats` (a `rm_statistics`), `summary`, `limits`, `histogram` and
  `first_row` of `rm_bulk_convert`, `rm_bulk_convert_u` (also `stats_std`) and `rm_bulk_factor_value`.
  The fields of `rm_statistics` have the same names; join two with `rm_stats_merge(into, other)`.

The counts, the smallest and the largest result with their rows of a merge agree with one call over
the joined input; the last bits of the mean and the standard deviation can differ. Sources: Welford
(1962) and Chan, Golub and LeVeque (1983), as for the C call above (locator missing, read none).

## Statistics in the same call (C#, JavaScript, Go and Java)

These four languages give the same statistics of each result column: `count`, `failed`, `mean`, a
sample standard deviation, and the smallest and the largest result with their rows in the whole file.
A failed row is counted and left out of the rest; a field that does not exist is NaN. The library
does the counting and the merge, never a loop of the language. The present bulk call does not change.

- C#: the optional parameters `statistics` (a `BulkStatistics`) and `firstRow` of
  `UnitsGlue.CallBatch`. Read with `statistics.Column(i)` (a `ColumnStatistics` record); join two with
  `BulkStatistics.Merge(a, b)`.
- JavaScript (wasm): an options object as the last argument, `{ statistics: true, firstRow }`.
  The result has `statistics.columns.<result name>` with the named fields; pass `statistics` of an
  earlier result to continue over chunks. Join two with `bulk.mergeStatistics(a, b)`.
- Go: a second function, `CallBatchStats(function, inputs, outputs, status, stats, firstRow)`, with
  `NewBulkStats(columns)`; read with `stats.Column(i)` (a `ColumnStats` struct); join two with
  `MergeBulkStats(a, b)`. `CallBatch` does not change.
- Java: a second method, `UnitsGlue.callBatchStats(function, inputs, outputs, status, statistics,
  firstRow)`, with `new BulkStatistics(columns)`; read with `statistics.column(i)`; join two with
  `BulkStatistics.merge(a, b)` or `UnitsGlue.statsMerge(into, other)`. `callBatch` does not change.

These four languages give the summary only: the limits, the histogram and the groups of the C call are
not in this release for them.

## Threads

Cut the rows into parts and run each part on its own thread. Join the results: they equal one
call. Each thread needs its own part of the output.

```rust
use ricemath_units_glue::{UNITS, bulk::call_batch};
let at = |s: &str| {
    f64::from(u32::try_from(UNITS.iter().position(|u| u.symbol == s).unwrap()).unwrap())
};
let all: [f64; 8] = core::array::from_fn(|i| f64::from(u32::try_from(i).unwrap()));
let mut out = [0.0; 8];
let mut status = [0_i32; 8];
std::thread::scope(|scope| {
    for (v, (o, s)) in all
        .chunks(2)
        .zip(out.chunks_mut(2).zip(status.chunks_mut(2)))
    {
        scope.spawn(move || {
            call_batch(0, &[v, &[at("ft")], &[at("m")]], &mut [o], s).unwrap();
        });
    }
});
assert!(status.iter().all(|s| *s == 0));
```

## R

`call_batch(name, inputs)` makes one call of the C library for a whole vector or data frame column.
It returns `results` (a list of vectors) and `status` (integer codes). A failed row is `NA` in each
result and its code is in `status`; a column of length 1 is used for every row.

```r
r <- call_batch("convert", list(c(1, 2, NaN), 1, 2))
r$status   # 0 0 1
r$results[[1]]
```

## MATLAB

`ricemath_unitsglue_call_batch(name, in1, in2, ...)` takes arrays and makes one call of the C
library. It returns a cell array of result arrays and an `int32` status array. A bad row is NaN
with its code in the status.

```matlab
[r, status] = ricemath_unitsglue_call_batch('convert', [1 2 NaN], 1, 2);
```

## Fortran

`rm_bulk_convert`, `rm_bulk_convert_u` and `rm_bulk_factor_value` take `real(c_double)` arrays and
make one call of the C library. They return 0, or a negative code of the C call (for example -4,
a column of a wrong length). A bad row is NaN with its code in the `status` array.

```fortran
c = rm_bulk_convert(value, [1.0_c_double], [2.0_c_double], result, status)
```

## Go

`CallBatch(function, inputs, outputs, status)` takes slices of `float64`. Go is a native port, so the loop is
inside the library: user code makes one public call. A failed row is NaN with its code in `status`; a column
of length 1 is used for every row. A call with a wrong shape returns a `*BulkError` with the code of the C call.

```go
id := unitsglue.BulkFind("convert")
err := unitsglue.CallBatch(uint32(id), [][]float64{values, {ft}, {m}}, [][]float64{out}, status)
```

## Java

`UnitsGlue.callBatch(id, inputs, outputs, status)` takes `double[][]` and an `int[]` and makes one call of the C
library. It returns 0 or a negative code of the C call (for example -4). A bad row is NaN with its code in `status`.

```java
int id = UnitsGlue.bulkFind("convert");
UnitsGlue.callBatch(id, new double[][]{values, {ft}, {m}}, new double[][]{out}, status);
```

## C#

`UnitsGlue.CallBatch(id, inputs, outputs, status)` takes `double[][]` and an `int[]` and makes one call of the C
library. It returns 0 or a negative code of the C call. A bad row is NaN with its code in `status`.

```csharp
var id = (uint)UnitsGlue.BulkFind("convert");
UnitsGlue.CallBatch(id, [values, [ft], [m]], [output], status);
```

## JavaScript (wasm)

`bulk.convert(value, from, to)`, `bulk.convertU(...)` and `bulk.factorValue(unit)` take `Float64Array` columns
(a number is one value for every row). One bulk call crosses into the wasm module one time for the whole
calculation, and the loop is inside the module. `bulk.unitIndex(symbol)` gives the index of a unit. The result
has a `Float64Array` for each result and an `Int32Array` `status`. A bad row is NaN with its code in `status`;
the rows are the longest column, and a column of another length (not 1) throws a `UnitsGlueError` with status 100.

```js
const m = await load();
const r = m.bulk.convert(Float64Array.of(1, 2, NaN), m.bulk.unitIndex('ft'), m.bulk.unitIndex('m'));
r.status; // Int32Array [ 0, 0, 1 ]
```

## C and Python

In C, call `rm_unitsglue_call_batch` with the function id, the number of rows, arrays of input
and output pointers and the status array; see [the C guide](../c-api.md). In Python, use
`call_batch` for the buffer protocol (for example `array.array`) and `call_array(name, inputs)`
for lists and NumPy arrays; `call_array` needs the `numpy` extra. See
[the Python page](../../python/README.md).
