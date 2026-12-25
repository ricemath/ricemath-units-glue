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

## C and Python

In C, call `rm_unitsglue_call_batch` with the function id, the number of rows, arrays of input
and output pointers and the status array; see [the C guide](../c-api.md). In Python, use
`call_batch` for the buffer protocol (for example `array.array`) and `call_array(name, inputs)`
for lists and NumPy arrays; `call_array` needs the `numpy` extra. See
[the Python page](../../python/README.md).
