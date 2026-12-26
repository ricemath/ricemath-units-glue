# Language coverage of the C functions

Each language test reads the C header `capi/include/ricemath_unitsglue.h`. Each C function needs a call in
the language, or a line in this table with the language, the function and a reason.
<<<<<<< HEAD
Swift calls all functions of the header, so they have no line here.
=======
Kotlin and PHP have a line for each bulk function, because bulk calls are offered in Rust, C and Python only.
>>>>>>> origin/dev-001

| Language | C function | Reason |
|---|---|---|
| Kotlin | rm_unitsglue_call_batch | bulk calls are offered in Rust, C and Python only |
| Kotlin | rm_unitsglue_bulk_find | bulk calls are offered in Rust, C and Python only |
| Kotlin | rm_unitsglue_bulk_shape | bulk calls are offered in Rust, C and Python only |
| PHP | rm_unitsglue_call_batch | bulk calls are offered in Rust, C and Python only |
| PHP | rm_unitsglue_bulk_find | bulk calls are offered in Rust, C and Python only |
| PHP | rm_unitsglue_bulk_shape | bulk calls are offered in Rust, C and Python only |

## Bulk functions that are missing

Ada, Perl, COBOL and Excel have no bulk call in their present list; each bulk function of the C table is
listed here as missing for each of them. They can come later. The other seven languages (R, MATLAB, Go,
JavaScript (wasm), Java, C# and Fortran) have all three, as `tests/bulk_wasm_and_parity.rs` checks.

| Language | Bulk function | Reason |
|---|---|---|
| Ada | convert | missing; can come later |
| Ada | convert_u | missing; can come later |
| Ada | factor_value | missing; can come later |
| Perl | convert | missing; can come later |
| Perl | convert_u | missing; can come later |
| Perl | factor_value | missing; can come later |
| COBOL | convert | missing; can come later |
| COBOL | convert_u | missing; can come later |
| COBOL | factor_value | missing; can come later |
| Excel | convert | missing; can come later |
| Excel | convert_u | missing; can come later |
| Excel | factor_value | missing; can come later |
