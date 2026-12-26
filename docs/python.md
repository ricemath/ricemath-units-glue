# Python interface

## Install

Run this command:

```sh
pip install pyrmathunitsglue
```

Then import the package:

```python
import pyrmathunitsglue
```

The package needs CPython 3.11 or later.
The workflow `.github/workflows/wheels.yml` builds wheels for these platforms:

- Linux x86_64 and aarch64
- macOS x86_64 and arm64
- Windows AMD64

A wheel has no runtime dependency.

### Build from source

You need a checkout of the repository, cargo and maturin.

1. Run this command from the repository root:

```sh
cd python && maturin build --release --locked --out ../target/wheels
```

2. Install the wheel file from `target/wheels/` with pip.

## Status

The `pyrmathunitsglue` package in `python/` is built with maturin as one abi3 wheel
per platform (`cp311-abi3-<platform>`, CPython 3.11 and later).
The wheel uses the compiled module `pyrmathunitsglue._native_pyo3` (pyo3, from
`python/pyo3/`), which calls the Rust core directly. The wheel also holds the Python files of the
ctypes layer (`_native.py`, `_functions.py`, `_errors.py`). The package exposes
17 operations, each with an `f64` and an `f32` form; it does not implement a
separate units engine.

`import pyrmathunitsglue` imports `_native_pyo3` when it is present; when it cannot
be imported, the package uses the ctypes layer over the C library of `capi/`. The
public names, signatures and error classes are the same in both. The ctypes
layer needs the C library: the wheel does not hold it, so set
`RICEMATH_UNITS_GLUE_LIB` (see Setup) to use the fallback.

## Call overhead: ctypes and pyo3

A ctypes call converts each argument to a C structure, calls through the C ABI
and copies the result record back into a Python dataclass. The pyo3 module reads
the Python values and builds the result in compiled code, so the per-call
overhead is smaller; the arithmetic in the Rust core is the same. For short calls
such as `convert` or `find_unit`, the call overhead is most of the time. The
measured numbers of one machine are in the commit message of this change; they
are not a guarantee.

## Why ctypes

`ctypes` calls the existing C ABI without a Python extension build or an added
runtime dependency. It stays as the fallback when the compiled module is not
present. Exact rational arithmetic, parsing and floating-point conversion all
run in the Rust core in both layers.

## Setup

From the repository root, build the C library and run the example:

```sh
cargo build --offline --locked --release -j 2 -p ricemath-units-glue-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the local package importable. Without
`RICEMATH_UNITS_GLUE_LIB` it loads the library from `_lib/` next to
`_native.py` and, when that file is absent, from
`target/release/`. The file is `libricemath_units_glue_capi.so` (Linux),
`libricemath_units_glue_capi.dylib` (macOS), or `ricemath_units_glue_capi.dll`
(Windows). To select another build, set `RICEMATH_UNITS_GLUE_LIB` to its path
before importing the package:

```sh
PYTHONPATH=python RICEMATH_UNITS_GLUE_LIB=/path/to/libricemath_units_glue_capi.so python3 python/examples/example.py
```

An explicit path takes precedence over the default; a load failure raises
`LibraryNotFoundError`. The package version is available as `__version__`.

## API

Each operation below has a matching C name prefixed with `rm_unitsglue_`.
Both Python names are listed: the name without a suffix uses C `double`, and
`_f32` uses C `float`. Python represents both results as `float`; the latter
holds the rounded binary32 value. Use records from the same precision when
combining calls. Text inputs and outputs are Python `str`, encoded as UTF-8
at the C boundary. `from_` is the Python spelling of the C parameter `from`.

| Python function | C function | Result |
|---|---|---|
| `product`, `product_f32` | `rm_unitsglue_product`, `rm_unitsglue_product_f32` | `Unit` |
| `quotient`, `quotient_f32` | `rm_unitsglue_quotient`, `rm_unitsglue_quotient_f32` | `Unit` |
| `power`, `power_f32` | `rm_unitsglue_power`, `rm_unitsglue_power_f32` | `Unit` |
| `root`, `root_f32` | `rm_unitsglue_root`, `rm_unitsglue_root_f32` | `Unit` |
| `factor_value`, `factor_value_f32` | `rm_unitsglue_factor_value`, `rm_unitsglue_factor_value_f32` | `float` |
| `conversion`, `conversion_f32` | `rm_unitsglue_conversion`, `rm_unitsglue_conversion_f32` | `Conversion` |
| `convert`, `convert_f32` | `rm_unitsglue_convert`, `rm_unitsglue_convert_f32` | `float` |
| `convert_exact`, `convert_exact_f32` | `rm_unitsglue_convert_exact`, `rm_unitsglue_convert_exact_f32` | `Rational` |
| `format_base`, `format_base_f32` | `rm_unitsglue_format_base`, `rm_unitsglue_format_base_f32` | `str`; also writes caller's `bytearray` |
| `symbol_of`, `symbol_of_f32` | `rm_unitsglue_symbol_of`, `rm_unitsglue_symbol_of_f32` | `str` |
| `find_unit`, `find_unit_f32` | `rm_unitsglue_find_unit`, `rm_unitsglue_find_unit_f32` | `Unit` |
| `find_prefix`, `find_prefix_f32` | `rm_unitsglue_find_prefix`, `rm_unitsglue_find_prefix_f32` | `Prefix` |
| `parse_unit`, `parse_unit_f32` | `rm_unitsglue_parse_unit`, `rm_unitsglue_parse_unit_f32` | `Unit` |
| `convert_text`, `convert_text_f32` | `rm_unitsglue_convert_text`, `rm_unitsglue_convert_text_f32` | `float` |
| `arguments`, `arguments_f32` | `rm_unitsglue_arguments`, `rm_unitsglue_arguments_f32` | tuple of `Argument` |
| `convert_table` | none (calls `convert_text` for each row) | `TableResult` |
| `TableResult` | none | Frozen record: `values`, `errors` (`None` or an exception that is not raised), `converted`, `failed`, `first_failed` |
| `Measured` | `rm_measured` | Record with `nominal` and `std_dev`; pass it to `convert` or `convert_text` to get a `Measured` result |
| `find_argument`, `find_argument_f32` | `rm_unitsglue_find_argument`, `rm_unitsglue_find_argument_f32` | `Argument` |
| `check_argument`, `check_argument_f32` | `rm_unitsglue_check_argument`, `rm_unitsglue_check_argument_f32` | `Conversion` |
| `bulk_shape` | `rm_unitsglue_bulk_find`, `rm_unitsglue_bulk_shape` | tuple: id, inputs, results |
| `call_batch` | `rm_unitsglue_call_batch` | `None`; fills the caller's output and status buffers, releases the lock |
| `call_array` | `rm_unitsglue_call_batch` | tuple of result arrays and status; needs the `numpy` extra |

`format_base(d, buf)` takes seven dimension exponents and a writable `bytearray`;
its return value is the written text, without a terminator. An insufficient
buffer raises an error. `arguments(krate, function, variant)` returns copied
rows without requiring the caller to manage a C buffer. `check_argument` takes
an `Argument` and the caller's `Unit`. See the
[C function table](c-api.md#function-table) for operation input order and the
[unit grammar and limits](../PLAN.md#design-points) for accepted unit text.

The remaining public names are records, error types and the error-kind enum:

| Python name | Fields or meaning | C counterpart |
|---|---|---|
| `Rational` | `num`, `den`: signed integers fitting i128 | `RmUnitsglueRational` |
| `Unit` | `exponents`: seven integers in kg, m, s, A, K, mol, cd order; `pi`; `factor_num`, `factor_den`, `offset_num`, `offset_den`: i128 integers; `value`: float | `RmUnitsglueUnit`, `RmUnitsglueUnit_f32` |
| `Conversion` | `ratio`: Rational, `pi`: integer, `zero`: Rational | `RmUnitsglueConversion` |
| `Prefix` | `symbol`, `name`: str; `exponent`: integer | `RmUnitsgluePrefix` |
| `Argument` | `krate`, `function`, `variant`, `name`, `stated`, `expression`: str; `role`: integer; `unit`: Unit | `RmUnitsglueArgument`, `RmUnitsglueArgument_f32` |
| `ErrorKind` | integer enum: Ok=0 through UnknownError=10 | C error-kind constants |
| `UnitsGlueError` | base exception for nonzero C status | C status and detail |
| `InvalidInputError` | invalid input; kind 1 | `INVALID_INPUT` |
| `UnitSyntaxError` | parser syntax; kind 2 | `SYNTAX` |
| `UnknownUnitError` | unknown unit; kind 3 | `UNKNOWN_UNIT` |
| `PrefixNotAllowedError` | forbidden prefix; kind 4 | `PREFIX_NOT_ALLOWED` |
| `AffineInCompoundError` | absolute temperature in compound; kind 5 | `AFFINE_IN_COMPOUND` |
| `DimensionMismatchError` | incompatible dimensions; kind 6 | `DIMENSION_MISMATCH` |
| `NoValueError` | unrepresentable result; kind 7 | `NO_VALUE` |
| `NullPointerError` | required pointer null; kind 8 | `NULL_POINTER` |
| `PanicError` | caught native panic; kind 9 | `PANIC` |
| `UnknownErrorError` | unrecognized core error; kind 10 | `UNKNOWN_ERROR` |
| `LibraryNotFoundError` | shared-library load failure; an OSError | no native call |

Records are frozen dataclasses. Their constructors store fields; operations
perform the native validation. All native error subclasses also derive from
`ValueError`, except `NoValueError`, which derives from `ArithmeticError`.

Every `UnitsGlueError` has `status` (full C code), `kind` (low byte as `ErrorKind`,
or an integer for an unknown kind), `kind_name` (C name), `name` (C parameter
name, possibly empty), `reason` (possibly empty), and `position` (zero-based C
parameter position, or `None`). This parameter position differs from the parser's
UTF-8 byte offset: the offset is `index`, present only when marked in the detail.
The optional fields `expected`, `found`, `index`, `expected_value`, and
`found_value` exist only when their corresponding detail bits are set. The
wrapper copies each exception's details before returning control to the caller.

## Threads

The C library has no stored state or last-error slot. Each Python call creates
its own native output and detail struct. `ctypes.CDLL` releases the Python lock
during native calls, so independent calls may run concurrently. Returned records
are immutable copies. Give each concurrent `format_base` call a separate writable
buffer, or synchronize access to shared buffers yourself.

`python/tests/test_threads.py::test_threads_equal_serial_bits` uses eight workers
to run every Rust result row four times, comparing each result to a serial call
bit for bit, and each error by class, status and name. It checks a 20-second limit.

## Equal bits

`python/tests/test_replay.py` decodes the `R` rows in the file selected by
`RICEMATH_UNITS_GLUE_RESULTS`. The gate creates this file by running the Rust
`fixture_results` example. Python results must equal that run's bits, with
binary32 packing for `_f32`, including fields of returned records. Exact integers,
text and error codes/fields must agree too. This checks the Python/C boundary;
the core's independent fixture routes remain the numeric reference checks.

To run the Python checks after building the C library:

```sh
mkdir -p target/python
cargo run --offline --locked -j 2 --quiet -p ricemath-units-glue-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python RICEMATH_UNITS_GLUE_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
```

Pytest is needed only to run these tests; it is not a runtime dependency.
The project gate also checks Python lint and formatting when ruff is available.

## Example

[The Python example](../python/examples/example.py) uses the same test inputs and
print formats as [the C99 example](../capi/examples/example.c). The output below
comes from running it. `python/tests/test_example.py` runs it in a subprocess,
checks this nonempty block against its output and the C guide's block, and checks
that the API tables name every member of `__all__`.

<!-- expected output of python/examples/example.py -->
```text
foot factor: 0.3048
force factor: 1
square foot factor: 0.09290304
3 ft in m: 0.9144
32 degF in degC (f32): 0
root error: code=513 kind=1 name=invalid_input position=1 field=n reason=must be 1 or greater
```
