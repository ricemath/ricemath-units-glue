# Blood performance

This page holds the benchmark instructions for the Blood port of ricemath-units-glue.
The member `blood/bench/` (package `bench`, not published) has one `bench_NAME` function for each computing function that a caller can reach.
The Blood step of the gate only compiles it with `blood check`. It runs no benchmark and compares no time, because time differs between computers.

## Run the benchmarks

Run each `blood` call with `BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1`, `ulimit -v 8388608` and `nice -n 10`.

```text
cd blood
blood bench --save before
blood bench --compare before
blood profile --alloc
```

Run `blood bench` two times or more and compare the runs on the same computer. The files that the tool saves stay out of git.
Line samples were not available (the kernel setting `perf_event_paranoid` is 4), so `blood profile --lines` was not used.

## Inputs

The inputs are fixed in `blood/bench/main.blood` and come from the cases of `examples/blood_table.rs`. Each result leaves through the return value.

## Functions without a benchmark

These functions have no benchmark yet. Fewer than 40 functions compute a result that the examples and the user page use, so the list below names the rest:

- `new`, `from_int`, `mul`, `recip`, `div`, `sub`, `powi` of the rational module: they take the private `Wide` type, so code outside the library cannot build their inputs.
- `convert_exact`, which takes a `Fraction` made from `Wide`.
- `call_batch`, `call_batch_f32`, `convert_table`, `convert_table_f32`, `convert_slice_f32`, `Converter_f32.apply`.
- `Dimension.new`, `Dimension.div`, `Dimension.powi`, `Dimension.is_dimensionless`, `Error.text` and the small accessors of `Unit`, `Conversion` and `Converter`.

The replay and the library tests cover them.

## Measurements

No before and after values are recorded yet: the library is unchanged for the baseline.
