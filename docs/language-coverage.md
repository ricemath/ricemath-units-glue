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

Perl offers the bulk and statistics functions as optional exports from `Math::RiceMath::UnitsGlue`;
see [the Perl guide](perl.md#call_batch_stats) for the array and hash forms.

## Bulk functions that are missing

<<<<<<< HEAD
Ada, Perl and COBOL have no bulk call in their present list; each bulk function of the C table is
=======
COBOL and Excel have no bulk call in their present list; each bulk function of the C table is
>>>>>>> b50abab9d6a4a757f39c7450914ca126128c9dc9
listed here as missing for each of them. The statistics names of the bulk call (`call_batch_stats` and
`stats_merge`) are listed as missing in the same way. They can come later.
Ada now offers native bulk calls and statistics. Perl and the other seven languages (R, MATLAB, Go,
JavaScript (wasm), Java, C# and Fortran) have all three, as `tests/bulk_wasm_and_parity.rs` checks.

| Language | Bulk function | Reason |
|---|---|---|
| COBOL | convert | missing; can come later |
| COBOL | convert_u | missing; can come later |
| COBOL | factor_value | missing; can come later |
<<<<<<< HEAD
| Ada | call_batch_stats | missing; can come later |
| Ada | stats_merge | missing; can come later |
| Perl | call_batch_stats | missing; can come later |
| Perl | stats_merge | missing; can come later |
=======
| Excel | convert | missing; can come later |
| Excel | convert_u | missing; can come later |
| Excel | factor_value | missing; can come later |
>>>>>>> b50abab9d6a4a757f39c7450914ca126128c9dc9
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
=======
| csharp | convert_table | It gives a record of several results; the single functions that it joins are in this language (see csharp/README.md). |
| csharp | stats_merge | the name is BulkStatistics.Merge; C# exposes summary-only statistics, merged through the C summary merge. |
| fortran | summary_merge | the name is rm_stats_merge; it merges the summary together with the requested limits and histogram. |
| go | bulk_shape | the name is BulkFunctions; each BulkFunction has Inputs and Outputs whose lengths give the shape |
| go | stats_merge | the name is MergeBulkStats |
| go | summary_count | the name is BulkStats.Column(i).Count |
| go | summary_failed | the name is BulkStats.Column(i).Failed |
| go | summary_init | the name is NewBulkStats; use one column for one summary |
| go | summary_max | the name is BulkStats.Column(i).Max and BulkStats.Column(i).MaxRow |
| go | summary_mean | the name is BulkStats.Column(i).Mean |
| go | summary_merge | the name is MergeBulkStats; use one column for one summary |
| go | summary_min | the name is BulkStats.Column(i).Min and BulkStats.Column(i).MinRow |
| go | summary_std_dev | the name is BulkStats.Column(i).StdDev |
| java | convert_table | It gives a record of several results; the single functions that it joins are in this language (see java/README.md). |
| matlab | summary_merge | the name is ricemath_unitsglue_merge_statistics; it merges the summary together with the requested limits and histogram. |
| r | summary_merge | the name is merge_statistics; it merges the summary together with the requested limits and histogram. |
| cobol | bulk_find | the id it returns is only used by call_batch, which COBOL cannot call (see call_batch); a function that has no caller has no use in COBOL |
| cobol | bulk_shape | the shape it returns is only used by call_batch, which COBOL cannot call (see call_batch) |
| cobol | call_batch | a column table is an array of pointers to arrays of doubles (`const double **`); COBOL has no pointer-to-pointer argument form in the CALL syntax of this library, and the batch result needs a record that a COBOL cell cannot hold |
| cobol | call_batch_stats | a column table is an array of pointers to arrays of doubles (`const double **`); COBOL has no pointer-to-pointer argument form in the CALL syntax of this library, and the batch result needs a record that a COBOL cell cannot hold; the statistics argument is also an array of pointers to nested C structs |
| cobol | convert_table | the call takes an array of pointers to unit texts (`const uint8_t *const *`) and fills a summary record; COBOL has no pointer-to-pointer argument form, and the single convert function that it joins is in this language |
| cobol | stats_merge | the statistics structure holds pointers to limits, histogram edges and groups in the layout of the C struct; COBOL cannot declare that layout |
| cobol | summary_count | the summary is an opaque caller-owned block with the layout of the C struct; COBOL has no way to declare that layout, so a COBOL program cannot make or read it |
| cobol | summary_failed | the summary is an opaque caller-owned block with the layout of the C struct; COBOL has no way to declare that layout, so a COBOL program cannot make or read it |
| cobol | summary_init | the summary is an opaque caller-owned block with the layout of the C struct; COBOL has no way to declare that layout, so a COBOL program cannot make or read it |
| cobol | summary_max | the summary is an opaque caller-owned block with the layout of the C struct; COBOL has no way to declare that layout, so a COBOL program cannot make or read it |
| cobol | summary_mean | the summary is an opaque caller-owned block with the layout of the C struct; COBOL has no way to declare that layout, so a COBOL program cannot make or read it |
| cobol | summary_merge | the summary is an opaque caller-owned block with the layout of the C struct; COBOL has no way to declare that layout, so a COBOL program cannot make or read it |
| cobol | summary_min | the summary is an opaque caller-owned block with the layout of the C struct; COBOL has no way to declare that layout, so a COBOL program cannot make or read it |
| cobol | summary_std_dev | the summary is an opaque caller-owned block with the layout of the C struct; COBOL has no way to declare that layout, so a COBOL program cannot make or read it |
| excel-xll | bulk_find | the result is a record or an array of cells; a cell holds one value, and the add-in registers single-result unit functions |
| excel-xll | bulk_shape | the result is a record or an array of cells; a cell holds one value, and the add-in registers single-result unit functions |
| excel-xll | call_batch | the call takes a table of rows and gives a record of results; the cell functions of the add-in take one row each |
| excel-xll | call_batch_stats | the result is a summary record with no cell form; a worksheet cell cannot hold it |
| excel-xll | convert_table | the result is a record or an array of cells; a cell holds one value, and the add-in registers single-result unit functions |
| excel-xll | stats_merge | the result is a summary record with no cell form; a worksheet cell cannot hold it |
| excel-xll | summary_count | the result is a summary record with no cell form; a worksheet cell cannot hold it |
| excel-xll | summary_failed | the result is a summary record with no cell form; a worksheet cell cannot hold it |
| excel-xll | summary_init | the result is a summary record with no cell form; a worksheet cell cannot hold it |
| excel-xll | summary_max | the result is a summary record with no cell form; a worksheet cell cannot hold it |
| excel-xll | summary_mean | the result is a summary record with no cell form; a worksheet cell cannot hold it |
| excel-xll | summary_merge | the result is a summary record with no cell form; a worksheet cell cannot hold it |
| excel-xll | summary_min | the result is a summary record with no cell form; a worksheet cell cannot hold it |
| excel-xll | summary_std_dev | the result is a summary record with no cell form; a worksheet cell cannot hold it |
| excel-xll | version | the add-in registers only functions with unit arguments, which tests/data replays; a build string has no replay data and no unit argument |
| go | convert_ratio | the forms of this language come with its own task |
| go | convert_i64 | the forms of this language come with its own task |
| go | convert_text_ratio | the forms of this language come with its own task |
| go | convert_text_i64 | the forms of this language come with its own task |
| ada | convert_ratio | the forms of this language come with its own task |
>>>>>>> b50abab9d6a4a757f39c7450914ca126128c9dc9
| ada | convert_i64 | the forms of this language come with its own task |
| ada | convert_ratio | the forms of this language come with its own task |
| ada | convert_text_i64 | the forms of this language come with its own task |
| ada | convert_text_ratio | the forms of this language come with its own task |
| cobol | convert_i64 | the forms of this language come with its own task |
| cobol | convert_ratio | the forms of this language come with its own task |
| cobol | convert_text_i64 | the forms of this language come with its own task |
| cobol | convert_text_ratio | the forms of this language come with its own task |
| csharp | convert_i64 | the forms of this language come with its own task |
| csharp | convert_ratio | the forms of this language come with its own task |
| csharp | convert_text_i64 | the forms of this language come with its own task |
| csharp | convert_text_ratio | the forms of this language come with its own task |
| excel | call_batch | It returns a record of result columns and per-row status; the cell API exposes individual conversions, not bulk result records. |
| excel | call_batch_stats | It returns a record of result columns, per-row status and opaque statistics handles; these are not cell values. |
| excel | convert_i64 | the forms of this language come with its own task |
| excel | convert_ratio | the forms of this language come with its own task |
| excel | convert_table | It gives a record of several results; the single functions that it joins are in this language. |
| excel | convert_text_i64 | the forms of this language come with its own task |
| excel | convert_text_ratio | the forms of this language come with its own task |
| excel | stats_merge | It requires opaque statistics handles owned by a module instance; a worksheet cell cannot hold a live handle. |
| excel | summary_count | It requires a caller-owned opaque summary block; the cell API has no summary block value or lifetime. |
| excel | summary_failed | It requires a caller-owned opaque summary block; the cell API has no summary block value or lifetime. |
| excel | summary_init | It requires a caller-owned opaque summary block; the cell API has no summary block value or lifetime. |
| excel | summary_max | It requires a caller-owned opaque summary block; the cell API has no summary block value or lifetime. |
| excel | summary_mean | It requires a caller-owned opaque summary block; the cell API has no summary block value or lifetime. |
| excel | summary_merge | It requires a caller-owned opaque summary block; the cell API has no summary block value or lifetime. |
| excel | summary_min | It requires a caller-owned opaque summary block; the cell API has no summary block value or lifetime. |
| excel | summary_std_dev | It requires a caller-owned opaque summary block; the cell API has no summary block value or lifetime. |
| excel-xll | convert_i64 | the forms of this language come with its own task |
| excel-xll | convert_ratio | the forms of this language come with its own task |
| excel-xll | convert_text_i64 | the forms of this language come with its own task |
| excel-xll | convert_text_ratio | the forms of this language come with its own task |
| fortran | convert_i64 | the forms of this language come with its own task |
| fortran | convert_ratio | the forms of this language come with its own task |
| fortran | convert_text_i64 | the forms of this language come with its own task |
| fortran | convert_text_ratio | the forms of this language come with its own task |
| go | convert_i64 | the forms of this language come with its own task |
| go | convert_ratio | the forms of this language come with its own task |
| go | convert_text_i64 | the forms of this language come with its own task |
| go | convert_text_ratio | the forms of this language come with its own task |
| java | convert_i64 | the forms of this language come with its own task |
| java | convert_ratio | the forms of this language come with its own task |
| java | convert_text_i64 | the forms of this language come with its own task |
| java | convert_text_ratio | the forms of this language come with its own task |
| matlab | convert_i64 | the forms of this language come with its own task |
| matlab | convert_ratio | the forms of this language come with its own task |
| matlab | convert_text_i64 | the forms of this language come with its own task |
| matlab | convert_text_ratio | the forms of this language come with its own task |
| perl | convert_i64 | the forms of this language come with its own task |
| perl | convert_ratio | the forms of this language come with its own task |
| perl | convert_text_i64 | the forms of this language come with its own task |
| perl | convert_text_ratio | the forms of this language come with its own task |
| r | convert_i64 | the forms of this language come with its own task |
| r | convert_ratio | the forms of this language come with its own task |
| r | convert_text_i64 | the forms of this language come with its own task |
| r | convert_text_ratio | the forms of this language come with its own task |
| wasm | convert_i64 | the forms of this language come with its own task |
| wasm | convert_ratio | the forms of this language come with its own task |
| wasm | convert_text_i64 | the forms of this language come with its own task |
| wasm | convert_text_ratio | the forms of this language come with its own task |
