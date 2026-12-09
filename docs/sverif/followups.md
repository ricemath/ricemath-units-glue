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
