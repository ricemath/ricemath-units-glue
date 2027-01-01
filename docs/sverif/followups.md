KEY_TAIL: SVERIF-FIX-R4-1-BINDING-DOC-CHECKLISTS
TITLE: Unitsglue SVERIF: Write the Perl, MATLAB and Excel item checklists
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1, D6.1. List each public Perl, MATLAB/Octave, Excel Office.js and XLL item with its units and dimension meaning, and add the missing text (no ignored test: no defect shown).
Files it may change: docs/perl.md, docs/matlab.md, docs/excel.md, docs/excel-xll.md, docs/sverif/report.md, tests/sverif.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public item of these bindings, when tests/sverif.rs runs, then a missing checklist entry fails the test.
2. Given the checklists, when tests/sverif.rs reads the report, then D6.1 is yes or each remaining item is named.

KEY_TAIL: SVERIF-FIX-R4-2-CORE-DOC-TEXT
TITLE: Unitsglue SVERIF: State the missing range and precision text
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1, D6.2 and D6.4. State that building a Prefix record is not checked against the table, state what Float::from_mantissa does with m of 2^MANTISSA_DIGITS or more, and describe the staged Rational and pi rounding for C. Change comments and documents only. Retry the SKIPPED D1.13 and D6.3 if their inputs are supplied (no ignored test: no defect shown).
Files it may change: src/table.rs, src/float.rs, docs/c-api.md, docs/sverif/report.md, tests/sverif.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the Prefix and from_mantissa docs, when tests/sverif.rs reads them, then both limits are stated.
2. Given docs/c-api.md, when tests/sverif.rs reads it, then it states where Rational is exact and where pi is rounded.

KEY_TAIL: SVERIF-FIX-R4-3-C-EXAMPLES
TITLE: Unitsglue SVERIF: Give every C export a compiling example
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1, D6.5, C part. Call each C name of the example map that is marked gap (no ignored test: no defect shown).
Files it may change: capi/examples/example.c, docs/sverif/report.md, tests/sverif.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the C header, when tests/sverif.rs runs, then no C row of the example map says gap.
2. Given example.c, when the gate compiles and runs it, then it exits 0.

KEY_TAIL: SVERIF-FIX-R4-4-GO-EXAMPLES
TITLE: Unitsglue SVERIF: Give every Go function an Example
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1, D6.5, Go part. Add an Example function for each Go row marked gap (no ignored test: no defect shown).
Files it may change: go/example_test.go, docs/sverif/report.md, tests/sverif.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the Go example map, when tests/sverif.rs runs, then no Go row says gap.
2. Given the Example functions, when go test runs in the gate, then every output matches.

KEY_TAIL: SVERIF-FIX-R4-5-RUST-EXAMPLES
TITLE: Unitsglue SVERIF: Give every core public item an example
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1, D6.5, core part. Add a compiling example for each core record, enum, constant and trait item that the report names as a gap. Change only comments in src (no ignored test: no defect shown).
Files it may change: src/dimension.rs, src/error.rs, src/float.rs, src/lib.rs, src/rational.rs, src/table.rs, src/unit.rs, tests/doc_examples.rs, docs/sverif/report.md, tests/sverif.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each named core item, when cargo test runs the doctests and tests/doc_examples.rs, then its example passes.
2. Given the item checklist, when tests/sverif.rs runs, then no core item is marked as without an example.

KEY_TAIL: SVERIF-FIX-R4-6-PLAN-STATEMENTS
TITLE: Unitsglue SVERIF: Correct the obsolete PLAN sentences
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1, D6.6. Apply the proposed corrections table of the report to PLAN.md (no ignored test: no defect shown).
Files it may change: PLAN.md, docs/sverif/report.md, tests/sverif.rs.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md, when tests/sverif.rs reads it, then the obsolete binding, stub and CI sentences are absent.
2. Given the corrected PLAN, when tests/sverif.rs reads the report, then D6.6 is yes and no D5 row is waived.

## Repair dispositions for the open findings

The six task descriptions above are retained as history. This table records their repair
or the reason a statement cannot be closed in this repository. It assigns no grade.

| Finding / statements | Disposition and proof |
|---|---|
| F1 / R4-1 / D6.1 | repaired: the four binding guides have an Item units checklist naming every scalar operation, its units and dimension meaning, including dimensionless metadata. Perl class selectors and the measured Excel conversion are also described. `cargo test --offline --locked -j 2 --test sverif repaired_binding_item_checklists` checks the entries; signature item docs state SI/IP semantics. |
| F1 / R4-2 / D6.2 | repaired: Prefix records are explicitly not table-validated, and Float::from_mantissa documents rounding at and above its exactness limit, including staged f64-to-f32 rounding. `cargo test --offline --locked -j 2 --test sverif repaired_range_and_precision_documentation` checks these limits. |
| F1 / R4-2 / D6.4 | repaired: docs/c-api.md explains exact Rational fields, rounding to nearest with ties to even, staged rational/pi multiplication, source-unit zero and the cached double scale. The range/precision test above checks this policy. |
| F1 / R4-3 / D6.5 C | repaired: capi/examples/example.c calls all 52 exports in the current header. `r3_3_c_and_go_items_map_to_example_or_gap` checks every name against that file, and `repaired_c_and_go_examples_have_no_gaps` rejects gap entries. Compile with `cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include capi/examples/example.c target/release/libricemath_units_glue_capi.a -ldl -lpthread -lm -o target/capi/sverif-example`, then run `target/capi/sverif-example`; the existing six printed lines are preserved. |
| F1 / R4-4 / D6.5 Go | repaired: all seventeen scalar functions have executable Examples in go/example_test.go. `go test ./...` from go/ checks the expected output; the two Rust map checks above prevent missing entries. |
| F1 / R4-5 / D6.5 core | repaired: type, enum/variant, constant, Float, table and pi-table examples are compiled by `cargo test --offline --locked -j 2 --doc`. `repaired_core_item_examples` rejects missing documented examples. Current Fraction examples cover the shared exact type; Rational is now its deprecated alias. factor_value and convert_text have explicit f32 examples. |
| F1 / R4-6 / D6.6 | cannot be closed by a PLAN edit: the owner standing rule forbids changes to an accepted task plan. The report's proposed-corrections table identifies each obsolete sentence. These historical deferrals never waive present D5 binding checks. No PLAN text was changed. |
| D1.13 / upstream inventory SKIPPED | cannot be closed in this offline checkout: the pinned upstream public-name inventories and original signature input specs are absent. Retained generated names prove only the local inventory. No external completeness claim is made. |
| D6.3 / external citation confirmation SKIPPED | cannot be closed here: the original pinned signature specs are absent, so independent confirmation of the generator's historical direct-read claim is unavailable. Existing provenance stays truthful; no locator or read state was invented. |
| Historical D7.7 / gate SKIPPED | the report already records a successful later gate retry. This session is explicitly forbidden to run the full gate; the factory must run tools/gate.sh on the repaired head. Focused checks are listed below; they do not assert GATE GREEN. |

There is no ignored test to enable: the focused SVERIF suite has zero ignored tests.
No numerical implementation, tolerance, fixture, generated table or dependency was changed.
The example-map regression was run before the repair and failed on the C gap entries.
New assertions have observable failures for missing checklist text, precision policy or examples.

### Focused validation of the repairs

- `cargo test --offline --locked -j 2 --test sverif --test doc_examples`: 51 SVERIF
  tests and 45 documentation tests passed, zero ignored; SVERIF execution took 0.53 s.
- `cargo test --offline --locked -j 2 --doc`: 96 passed, zero ignored.
- `cargo clippy --offline --locked -j 2 --lib --test sverif -- -D warnings`: passed.
- `go test ./...` and `go vet ./...` in go/: passed.
- C example: strict C99 compilation including conversion, shadow, qualifier, format and
  analyzer warnings passed; execution returned zero with the documented six output lines.
  clang-tidy and cppcheck passed without a new exception.
- Page, bibliography, public-function documentation, fixture hash, spec consistency,
  basics and lint-baseline checkers passed. Full tools/gate.sh remains for the factory.
