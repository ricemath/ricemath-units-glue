# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (crate `ricemath-units-glue-wasm`, not published) builds a WebAssembly
module with a plain C ABI: no import, no wasm-bindgen. It uses the code and the detail struct of
the C library `capi/` (see `c-api.md`).

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | The module `wasm/`, the calls of 17 functions, this document | done |
| 2 | The JavaScript wrapper | not yet |
| 3 | The gate step with the types check and the fixture replay | not yet |
| 4 | The document and the example of the wrapper | not yet |

## Module ABI

Build: `cargo build --release --target wasm32-unknown-unknown -p ricemath-units-glue-wasm`.

All numbers are `f64`. An address is a `u32` offset into the module memory.

Call order:

1. `rm_unitsglue_wasm_args(count) -> u32`: sizes the argument list (all 0.0) and returns its
   address. Write the `count` values there. Take the address again after every call: the memory
   can move.
2. `rm_unitsglue_wasm_call(function) -> i32` (`f64` arithmetic) or
   `rm_unitsglue_wasm_call_f32(function) -> i32` (each float argument is rounded to `f32`). The
   return value is the status.
3. On status 0, read `rm_unitsglue_wasm_result_len()` values at `rm_unitsglue_wasm_result_ptr()`.
   On a failure the result list is empty and `rm_unitsglue_wasm_error_ptr()` is the address of the
   error detail (the struct `RmUnitsglueErrorDetail` of the C library, 208 bytes: `code`, `set`,
   `expected`, `found`, `index`, `expected_value`, `found_value`, `field[32]`, `reason[128]`).

Other exports: `rm_unitsglue_wasm_function_count()`, `rm_unitsglue_wasm_function_name(function)`
(address of a 0 ended text, 0 for an unknown number), `rm_unitsglue_wasm_status_name(status)` and
`rm_unitsglue_wasm_version()` (addresses of 0 ended texts).

Status codes: 0 is success. A core error gives its C code (`kind + 256 * (position + 1)`; the
positions are those of the C parameters of the same function). 100
(`RM_UNITSGLUE_WASM_BAD_CALL`, name `bad_call`) is a wrong argument count, an unknown function
number, a value that is not an integer where one is needed, or a list of more than 16777216 values.

Records:

- Integer: a float with an integer value. An `i128` is 4 limbs of 32 bits, least significant
  first, two's complement.
- Rational: numerator (4), denominator (4).
- Unit (25 values): 7 exponents in the order kg, m, s, A, K, mol, cd; pi power; factor numerator (4);
  factor denominator (4); offset numerator (4); offset denominator (4); value. On input the value is
  ignored and an offset must be 0 (as in the C library). On output the value is the factor in the
  float type of the call.
- Conversion (17 values): ratio (8), pi power, zero (8).
- Text: UTF-8 bytes, one per value. A text before the last text of a list has its byte count in
  front. The last text is the rest of the list.
- Argument row: role (0 input, 1 output), unit (25), then krate, function, variant, name, stated and
  expression, each as a byte count and the bytes.

| No. | Function | Arguments | Result |
| --- | --- | --- | --- |
| 0 | `product` | unit a, unit b | unit |
| 1 | `quotient` | unit a, unit b | unit |
| 2 | `power` | unit u, k | unit |
| 3 | `root` | unit u, n | unit |
| 4 | `factor_value` | unit u | value |
| 5 | `conversion` | unit from, unit to | conversion |
| 6 | `convert` | value, unit from, unit to | value |
| 7 | `convert_exact` | rational value, unit from, unit to | rational |
| 8 | `format_base` | 7 exponents, buffer size | text |
| 9 | `symbol_of` | unit u | text |
| 10 | `find_unit` | text symbol | unit |
| 11 | `find_prefix` | text symbol | exponent, symbol (byte count and bytes), name bytes |
| 12 | `parse_unit` | text | unit |
| 13 | `convert_text` | value, text from (byte count and bytes), text to | value |
| 14 | `arguments` | krate (byte count and bytes), function (byte count and bytes), variant | row count, rows |
| 15 | `find_argument` | krate, function, variant (each with byte count), name | argument row |
| 16 | `check_argument` | unit of the argument, unit | conversion |

The function numbers follow the export lines of `capi/src/lib.rs`. A core function without a C
export line has a later number and is called on the Rust core directly; none exists in part 1.
