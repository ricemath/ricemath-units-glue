# Language coverage of the C functions

Each language test reads the C header `capi/include/ricemath_unitsglue.h`. Each C function needs a call in
the language, or a line in this table with the language, the function and a reason.
PHP calls all functions of the header, so they have no line here.
Kotlin has a line for each bulk function, because bulk calls are offered in Rust, C and Python only.

| Language | C function | Reason |
|---|---|---|
| Kotlin | rm_unitsglue_call_batch | bulk calls are offered in Rust, C and Python only |
| Kotlin | rm_unitsglue_bulk_find | bulk calls are offered in Rust, C and Python only |
| Kotlin | rm_unitsglue_bulk_shape | bulk calls are offered in Rust, C and Python only |
