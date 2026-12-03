# C library

`capi/` is an unpublished, thin C ABI over `ricemath-units-glue`. It has no
formula of its own: it calls the Rust core and preserves the bits of its floating
results for the selected precision. There are 37 exported functions: 17 operations
with a `double` entry point and a `float` twin, and three fixed helpers.
The batch `converter` and `convert_slice` API is not exported.

## Build and link

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-units-glue-capi
```

Include `ricemath_unitsglue.h` from `capi/include/`. On Linux, link the example
with the static archive and the system libraries used by the Rust runtime:

```sh
mkdir -p target/capi
cc -std=c99 -I capi/include capi/examples/example.c \
  target/release/libricemath_units_glue_capi.a -ldl -lpthread -lm \
  -o target/capi/example-static
target/capi/example-static
```

For the shared library, the runtime search path below is relative to the
executable, so it finds `target/release/libricemath_units_glue_capi.so`:

```sh
cc -std=c99 -I capi/include capi/examples/example.c \
  -L target/release -lricemath_units_glue_capi \
  -Wl,-rpath,'$ORIGIN/../release' -o target/capi/example-shared
target/capi/example-shared
```

These link commands target Linux; other platforms use their own shared library
suffixes, runtime search paths and system link flags. The header supports C99
and C++11 (with `extern "C"` declarations).

The header is generated from `capi/src/lib.rs`, not maintained by hand:

```sh
python3 -I tools/gen_capi.py
python3 -I tools/gen_capi.py --check
```

## Names, arguments and ownership

Names start with `rm_unitsglue_`, followed by the Rust function name in snake
case. The unsuffixed entry point uses `double`; its `_f32` twin uses `float` and
`RmUnitsglueUnit_f32` / `RmUnitsglueArgument_f32` where applicable. Even operations
whose other arguments have no floating type have both names. The three fixed
helpers have no twin.

Inputs come first, then outputs, then an optional `RmUnitsglueErrorDetail *detail`.
Every operation returns an `int32_t` status. Output pointers must be writable;
input pointers must be aligned and valid for the indicated type and length.
A null required pointer returns an error. An empty slice still needs a nonnull
pointer with length zero. Text input is UTF-8 bytes plus a `size_t` byte length;
it does not need a trailing zero. Lengths exclude any trailing zero.
Do not overlap input, output, or detail storage.

Storage belongs to the caller. On success the operation writes its output first,
then clears detail to zero. On error the output stays unchanged and detail is
written once. Passing `NULL` for detail suppresses that write. Nothing is
allocated or returned for the caller to free.

`RmUnitsglueText` contains a static, read-only pointer and byte length, without
a trailing zero guarantee. `format_base` writes bytes into a caller buffer,
returns their count through `out`, and does not append a zero. `arguments` copies
rows into a caller buffer; `buf_cap` must accommodate the complete result and
`count` receives the number written. Argument role 0 means input, 1 means output.

A unit contains seven dimension exponents in order `kg, m, s, A, K, mol, cd`,
an exact factor and offset, a pi exponent, and an output-only floating `value`
(the factor). The `value` field is ignored on input. Exact integers are split
as `RmUnitsglueI128 { uint64_t lo; int64_t hi; }`, representing
`hi * 2^64 + lo`; rational denominators must be valid and nonzero.
`RmUnitsglueConversion` stores an exact ratio, pi exponent and source zero point:
`target = (source - zero) * ratio * pi^pi`.

The current C unit-struct input path rejects a nonzero offset, including units
returned for `degC` and `degF`. Use `rm_unitsglue_convert_text` or its `_f32` twin
for absolute temperature conversions. Linear temperature differences use
`delta_degC` or `delta_degF`. The Rust parser domains and arithmetic limits still
apply; see [the Rust guide](guide/index.md).

## Codes and details

Success is code 0. A failure is either the kind alone or
`kind + 256 * (position + 1)`. Use `rm_unitsglue_error_kind(code)` (equivalent to
`code & 255`) to extract the kind, and `rm_unitsglue_error_kind_name(code)` to
obtain a static zero-terminated name. For a nonzero code, `code / 256 - 1` is the
zero-based C parameter position, or -1 when no parameter was matched. This is
not a parser byte offset. A matched core invalid-input name identifies the C
parameter; no match gives the kind alone. Null checks select the first null
required pointer in parameter order.

| Kind constant (`RM_UNITSGLUE_` prefix) | Value | Name | Meaning |
|---|---|---|---|
| `OK` | 0 | `ok` | Success |
| `INVALID_INPUT` | 1 | `invalid_input` | Invalid value, unit, name or buffer capacity |
| `SYNTAX` | 2 | `syntax` | Invalid unit expression |
| `UNKNOWN_UNIT` | 3 | `unknown_unit` | Unknown unit or prefix |
| `PREFIX_NOT_ALLOWED` | 4 | `prefix_not_allowed` | Prefix refused by the unit |
| `AFFINE_IN_COMPOUND` | 5 | `affine_in_compound` | Absolute temperature in a compound expression |
| `DIMENSION_MISMATCH` | 6 | `dimension_mismatch` | Incompatible dimensions |
| `NO_VALUE` | 7 | `no_value` | Exact limit exceeded or unrepresentable result |
| `NULL_POINTER` | 8 | `null_pointer` | Required pointer is null |
| `PANIC` | 9 | `panic` | Internal panic caught by the default std build |
| `UNKNOWN_ERROR` | 10 | `unknown` | Unrecognized core error |

Unrecognized low-byte values also have name `unknown`. The fixed functions
`error_kind`, `error_kind_name` and `version` have no detail parameter;
`version` returns a static zero-terminated package version string.

The caller-owned detail struct is declared in the header:

```c
typedef struct RmUnitsglueErrorDetail {
    int32_t code;
    uint32_t set;
    uint64_t expected;
    uint64_t found;
    uint64_t index;
    double expected_value;
    double found_value;
    char field[32];
    char reason[128];
} RmUnitsglueErrorDetail;
```

`code` repeats the returned status. `field` is the matched C parameter name
(or empty); `reason` is the core reason when available (or empty). Both strings
are zero-terminated, truncated at a UTF-8 boundary if needed. Numeric fields are
meaningful only when their bit is present in `set`:

| Bit constant (`RM_UNITSGLUE_DETAIL_` prefix) | Value | Field |
|---|---|---|
| `EXPECTED` | 1 | `expected` |
| `FOUND` | 2 | `found` |
| `INDEX` | 4 | `index` |
| `EXPECTED_VALUE` | 8 | `expected_value` |
| `FOUND_VALUE` | 16 | `found_value` |

The current wrapper sets `INDEX` for parser and lookup byte positions. Other
numeric slots remain zero with their bits clear. For example, a syntax failure
can have parameter position -1 but a meaningful UTF-8 byte offset in `index`.

## Threads

The C library has no stored state, thread-local error, or last-error slot.
Independent calls can run concurrently with separate caller-owned output and
detail storage. Returned static text is read-only and remains valid for the
library's lifetime. Callers must synchronize access to any writable storage they
share between threads.

## Function table

The paired names below list 34 exports. Each pair uses the same argument order;
the `_f32` form substitutes the float and unit/argument types described above.
Arguments and outputs below omit the final optional `detail`. Text arguments
are expanded as `(pointer, byte_length)` in the header. The exact C types and
prototypes are in [the generated header](../capi/include/ricemath_unitsglue.h).

| C function pair | Input arguments | Outputs | Rust function |
|---|---|---|---|
| `rm_unitsglue_product`, `rm_unitsglue_product_f32` | `a`, `b` unit pointers | `out`: unit | `algebra::product` |
| `rm_unitsglue_quotient`, `rm_unitsglue_quotient_f32` | `a`, `b` unit pointers | `out`: unit | `algebra::quotient` |
| `rm_unitsglue_power`, `rm_unitsglue_power_f32` | `u` unit pointer, `k` int32 | `out`: unit | `algebra::power` |
| `rm_unitsglue_root`, `rm_unitsglue_root_f32` | `u` unit pointer, `n` int32 | `out`: unit | `algebra::root` |
| `rm_unitsglue_factor_value`, `rm_unitsglue_factor_value_f32` | `u` unit pointer | `out`: floating value | `algebra::factor_value` |
| `rm_unitsglue_conversion`, `rm_unitsglue_conversion_f32` | `from`, `to` unit pointers | `out`: conversion | `algebra::conversion` |
| `rm_unitsglue_convert`, `rm_unitsglue_convert_f32` | `value`, `from`, `to` unit pointers | `out`: floating value | `convert::convert` |
| `rm_unitsglue_convert_exact`, `rm_unitsglue_convert_exact_f32` | `value` rational pointer, `from`, `to` unit pointers | `out`: rational | `convert::convert_exact` |
| `rm_unitsglue_format_base`, `rm_unitsglue_format_base_f32` | `d` pointer to 7 int32 exponents, `buf`, `buf_len` | `buf`: base text; `out`: byte count | `format::format_base` |
| `rm_unitsglue_symbol_of`, `rm_unitsglue_symbol_of_f32` | `u` unit pointer | `out`: static text | `format::symbol_of` |
| `rm_unitsglue_find_unit`, `rm_unitsglue_find_unit_f32` | `symbol`, `symbol_len` | `out`: unit | `lookup::find_unit` |
| `rm_unitsglue_find_prefix`, `rm_unitsglue_find_prefix_f32` | `symbol`, `symbol_len` | `out`: prefix | `lookup::find_prefix` |
| `rm_unitsglue_parse_unit`, `rm_unitsglue_parse_unit_f32` | `text`, `text_len` | `out`: unit | `parse::parse_unit` |
| `rm_unitsglue_convert_text`, `rm_unitsglue_convert_text_f32` | `value`, `from`, `from_len`, `to`, `to_len` | `out`: floating value | `parse::convert_text` |
| `rm_unitsglue_arguments`, `rm_unitsglue_arguments_f32` | `krate`, `krate_len`, `function`, `function_len`, `variant`, `variant_len`, `buf`, `buf_cap` | `buf`: argument rows; `count`: row count | `signature::arguments` |
| `rm_unitsglue_find_argument`, `rm_unitsglue_find_argument_f32` | `krate`, `krate_len`, `function`, `function_len`, `variant`, `variant_len`, `name`, `name_len` | `out`: argument row | `signature::find_argument` |
| `rm_unitsglue_check_argument`, `rm_unitsglue_check_argument_f32` | `argument` row pointer, `unit` pointer | `out`: conversion | `signature::check_argument` |

| Fixed C function | Arguments | Return | Rust implementation |
|---|---|---|---|
| `rm_unitsglue_error_kind` | `code` int32 | int32 low byte | C ABI helper; no core call |
| `rm_unitsglue_error_kind_name` | `code` int32 | static C string | C ABI helper; no core call |
| `rm_unitsglue_version` | none | static C string | C ABI helper; package version |

## Example

[The C99 program](../capi/examples/example.c) prints five typical results and
one failed root call with its full code, kind, name, parameter position, field
and reason. The numbers are example inputs. The gate builds and runs both link
variants and compares their output byte for byte with the block below.

<!-- expected output of capi/examples/example.c -->
```text
foot factor: 0.3048
force factor: 1
square foot factor: 0.09290304
3 ft in m: 0.9144
32 degF in degC (f32): 0
root error: code=513 kind=1 name=invalid_input position=1 field=n reason=must be 1 or greater
```
