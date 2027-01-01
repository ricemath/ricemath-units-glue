# Language coverage of the C functions

Each language test reads the C header `capi/include/ricemath_unitsglue.h`. Each C function needs a call in
the language, or a line in this table with the language, the function and a reason.
Swift calls all functions of the header except the bulk functions.
Kotlin, PHP and Swift have a line for each bulk function, because bulk calls are offered in Rust, C and Python only.

| Language | C function | Reason |
|---|---|---|
| Kotlin | rm_unitsglue_call_batch | bulk calls are offered in Rust, C and Python only |
| Kotlin | rm_unitsglue_bulk_find | bulk calls are offered in Rust, C and Python only |
| Kotlin | rm_unitsglue_bulk_shape | bulk calls are offered in Rust, C and Python only |
| PHP | rm_unitsglue_call_batch | bulk calls are offered in Rust, C and Python only |
| PHP | rm_unitsglue_bulk_find | bulk calls are offered in Rust, C and Python only |
| PHP | rm_unitsglue_bulk_shape | bulk calls are offered in Rust, C and Python only |
| Swift | rm_unitsglue_call_batch | bulk calls are offered in Rust, C and Python only |
| Swift | rm_unitsglue_bulk_find | bulk calls are offered in Rust, C and Python only |
| Swift | rm_unitsglue_bulk_shape | bulk calls are offered in Rust, C and Python only |
| Kotlin | rm_unitsglue_summary_init | bulk statistics are offered in Rust and C only |
| Kotlin | rm_unitsglue_summary_merge | bulk statistics are offered in Rust and C only |
| Kotlin | rm_unitsglue_summary_count | bulk statistics are offered in Rust and C only |
| Kotlin | rm_unitsglue_summary_failed | bulk statistics are offered in Rust and C only |
| Kotlin | rm_unitsglue_summary_mean | bulk statistics are offered in Rust and C only |
| Kotlin | rm_unitsglue_summary_std_dev | bulk statistics are offered in Rust and C only |
| Kotlin | rm_unitsglue_summary_min | bulk statistics are offered in Rust and C only |
| Kotlin | rm_unitsglue_summary_max | bulk statistics are offered in Rust and C only |
| Kotlin | rm_unitsglue_call_batch_stats | bulk statistics are offered in Rust and C only |
| Kotlin | rm_unitsglue_stats_merge | bulk statistics are offered in Rust and C only |
| Kotlin | rm_unitsglue_convert_table | It gives a record of several results; the single functions that it joins are in this language. |
| Kotlin | rm_unitsglue_convert_table_f32 | It gives a record of several results; the single functions that it joins are in this language. |
| PHP | rm_unitsglue_summary_init | bulk statistics are offered in Rust and C only |
| PHP | rm_unitsglue_summary_merge | bulk statistics are offered in Rust and C only |
| PHP | rm_unitsglue_summary_count | bulk statistics are offered in Rust and C only |
| PHP | rm_unitsglue_summary_failed | bulk statistics are offered in Rust and C only |
| PHP | rm_unitsglue_summary_mean | bulk statistics are offered in Rust and C only |
| PHP | rm_unitsglue_summary_std_dev | bulk statistics are offered in Rust and C only |
| PHP | rm_unitsglue_summary_min | bulk statistics are offered in Rust and C only |
| PHP | rm_unitsglue_summary_max | bulk statistics are offered in Rust and C only |
| PHP | rm_unitsglue_call_batch_stats | bulk statistics are offered in Rust and C only |
| PHP | rm_unitsglue_stats_merge | bulk statistics are offered in Rust and C only |
| PHP | rm_unitsglue_convert_table | It gives a record of several results; the single functions that it joins are in this language. |
| PHP | rm_unitsglue_convert_table_f32 | It gives a record of several results; the single functions that it joins are in this language. |
| Swift | rm_unitsglue_summary_init | bulk statistics are offered in Rust and C only |
| Swift | rm_unitsglue_summary_merge | bulk statistics are offered in Rust and C only |
| Swift | rm_unitsglue_summary_count | bulk statistics are offered in Rust and C only |
| Swift | rm_unitsglue_summary_failed | bulk statistics are offered in Rust and C only |
| Swift | rm_unitsglue_summary_mean | bulk statistics are offered in Rust and C only |
| Swift | rm_unitsglue_summary_std_dev | bulk statistics are offered in Rust and C only |
| Swift | rm_unitsglue_summary_min | bulk statistics are offered in Rust and C only |
| Swift | rm_unitsglue_summary_max | bulk statistics are offered in Rust and C only |
| Swift | rm_unitsglue_call_batch_stats | bulk statistics are offered in Rust and C only |
| Swift | rm_unitsglue_stats_merge | bulk statistics are offered in Rust and C only |
| Swift | rm_unitsglue_convert_table | It gives a record of several results; the single functions that it joins are in this language. |
| Swift | rm_unitsglue_convert_table_f32 | It gives a record of several results; the single functions that it joins are in this language. |

| Kotlin | rm_unitsglue_convert_ratio | the forms of this language come with its own task |
| Kotlin | rm_unitsglue_convert_i64 | the forms of this language come with its own task |
| Kotlin | rm_unitsglue_convert_text_ratio | the forms of this language come with its own task |
| Kotlin | rm_unitsglue_convert_text_i64 | the forms of this language come with its own task |
| PHP | rm_unitsglue_convert_ratio | the forms of this language come with its own task |
| PHP | rm_unitsglue_convert_i64 | the forms of this language come with its own task |
| PHP | rm_unitsglue_convert_text_ratio | the forms of this language come with its own task |
| PHP | rm_unitsglue_convert_text_i64 | the forms of this language come with its own task |
| Swift | rm_unitsglue_convert_ratio | the forms of this language come with its own task |
| Swift | rm_unitsglue_convert_i64 | the forms of this language come with its own task |
| Swift | rm_unitsglue_convert_text_ratio | the forms of this language come with its own task |
| Swift | rm_unitsglue_convert_text_i64 | the forms of this language come with its own task |

## Bulk functions that are missing

Ada, Perl and COBOL have no bulk call in their present list; each bulk function of the C table is
listed here as missing for each of them. The statistics names of the bulk call (`call_batch_stats` and
`stats_merge`) are listed as missing in the same way. They can come later. The other seven languages (R, MATLAB, Go,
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
| Ada | call_batch_stats | missing; can come later |
| Ada | stats_merge | missing; can come later |
| Perl | call_batch_stats | missing; can come later |
| Perl | stats_merge | missing; can come later |
| COBOL | call_batch_stats | missing; can come later |
| COBOL | stats_merge | missing; can come later |

## Functions that a language does not have yet

This page lists functions that a language cannot offer, and says why. Functions that are only not written yet are in
`tools/language_gaps/LANGUAGE.txt` (one sorted function name per line). The check
`tools/check_language_functions.py` compares each language folder with the C header and keeps those lists. Each list only becomes shorter. A language with no gap has no file.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not have
the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of
finished functions.

| language | function | reason |
|---|---|---|
<<<<<<< HEAD
| excel | call_batch | It returns a record of result columns and per-row status; the cell API exposes individual conversions, not bulk result records. |
| excel | call_batch_stats | It returns a record of result columns, per-row status and opaque statistics handles; these are not cell values. |
| excel | convert_table | It gives a record of several results; the single functions that it joins are in this language. |
| excel | stats_merge | It requires opaque statistics handles owned by a module instance; a worksheet cell cannot hold a live handle. |
| excel | summary_count | It requires a caller-owned opaque summary block; the cell API has no summary block value or lifetime. |
| excel | summary_failed | It requires a caller-owned opaque summary block; the cell API has no summary block value or lifetime. |
| excel | summary_init | It requires a caller-owned opaque summary block; the cell API has no summary block value or lifetime. |
| excel | summary_max | It requires a caller-owned opaque summary block; the cell API has no summary block value or lifetime. |
| excel | summary_mean | It requires a caller-owned opaque summary block; the cell API has no summary block value or lifetime. |
| excel | summary_merge | It requires a caller-owned opaque summary block; the cell API has no summary block value or lifetime. |
| excel | summary_min | It requires a caller-owned opaque summary block; the cell API has no summary block value or lifetime. |
| excel | summary_std_dev | It requires a caller-owned opaque summary block; the cell API has no summary block value or lifetime. |
=======
| wasm | convert_ratio | the forms of this language come with its own task |
| wasm | convert_i64 | the forms of this language come with its own task |
| wasm | convert_text_ratio | the forms of this language come with its own task |
| wasm | convert_text_i64 | the forms of this language come with its own task |
| go | convert_ratio | the forms of this language come with its own task |
| go | convert_i64 | the forms of this language come with its own task |
| go | convert_text_ratio | the forms of this language come with its own task |
| go | convert_text_i64 | the forms of this language come with its own task |
| ada | convert_ratio | the forms of this language come with its own task |
| ada | convert_i64 | the forms of this language come with its own task |
| ada | convert_text_ratio | the forms of this language come with its own task |
| ada | convert_text_i64 | the forms of this language come with its own task |
| r | convert_ratio | the forms of this language come with its own task |
| r | convert_i64 | the forms of this language come with its own task |
| r | convert_text_ratio | the forms of this language come with its own task |
| r | convert_text_i64 | the forms of this language come with its own task |
| java | convert_ratio | the forms of this language come with its own task |
| java | convert_i64 | the forms of this language come with its own task |
| java | convert_text_ratio | the forms of this language come with its own task |
| java | convert_text_i64 | the forms of this language come with its own task |
| csharp | convert_ratio | the forms of this language come with its own task |
| csharp | convert_i64 | the forms of this language come with its own task |
| csharp | convert_text_ratio | the forms of this language come with its own task |
| csharp | convert_text_i64 | the forms of this language come with its own task |
| fortran | convert_ratio | the forms of this language come with its own task |
| fortran | convert_i64 | the forms of this language come with its own task |
| fortran | convert_text_ratio | the forms of this language come with its own task |
| fortran | convert_text_i64 | the forms of this language come with its own task |
| cobol | convert_ratio | the forms of this language come with its own task |
| cobol | convert_i64 | the forms of this language come with its own task |
| cobol | convert_text_ratio | the forms of this language come with its own task |
| cobol | convert_text_i64 | the forms of this language come with its own task |
| perl | convert_ratio | the forms of this language come with its own task |
| perl | convert_i64 | the forms of this language come with its own task |
| perl | convert_text_ratio | the forms of this language come with its own task |
| perl | convert_text_i64 | the forms of this language come with its own task |
| matlab | convert_ratio | the forms of this language come with its own task |
| matlab | convert_i64 | the forms of this language come with its own task |
| matlab | convert_text_ratio | the forms of this language come with its own task |
| matlab | convert_text_i64 | the forms of this language come with its own task |
| excel | convert_ratio | the forms of this language come with its own task |
| excel | convert_i64 | the forms of this language come with its own task |
| excel | convert_text_ratio | the forms of this language come with its own task |
| excel | convert_text_i64 | the forms of this language come with its own task |
| excel-xll | convert_ratio | the forms of this language come with its own task |
| excel-xll | convert_i64 | the forms of this language come with its own task |
| excel-xll | convert_text_ratio | the forms of this language come with its own task |
| excel-xll | convert_text_i64 | the forms of this language come with its own task |
>>>>>>> ff2308bf18f1824a46c5c818e282aefcc9b90a88
