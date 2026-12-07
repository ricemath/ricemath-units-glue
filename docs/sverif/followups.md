KEY_TAIL: SVERIF-FIX-R3-1-CORE-BOUNDARY-PROOFS
TITLE: Unitsglue SVERIF: Prove the core algebra boundaries still open
SIZE: m
DEPENDS_ON: none
TEXT: Findings D3.3, D3.6, D3.7, D3.9, D3.10 (no ignored test: no defect shown). Add the normal-boundary neighbor sweep, the operand-name matrix of product/quotient/root, i128 boundary proofs with independent Fractions, dimension exponent and pi +/-8 conversion checks, and the pi obstruction of root.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh O points at each boundary, when tests/sverif.rs runs, then D3.3 and D3.7 assert exact fields and full error fields.
2. Given the operand-name matrix, when tests/sverif.rs runs, then D3.6, D3.9 and D3.10 assert typed results or errors for every cell.

KEY_TAIL: SVERIF-FIX-R3-2-BINDING-FRESH-CHECKS
TITLE: Unitsglue SVERIF: Add fresh per-export checks for the C, Go and exact-record bindings
SIZE: m
DEPENDS_ON: none
TEXT: Findings D5.2, D5.3, D5.4, D5.8, D5.13 (no ignored test: no defect shown). Add fresh independent checks per operation and export, the output/detail read of each C export, and exact-record checks for C, wasm, Python and Go.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh O points, when each binding runs them, then D5.2, D5.3 and D5.8 compare every operation with the oracle digits.
2. Given each C export, when its output and detail are read, then D5.4 and D5.13 assert them against the core record.

KEY_TAIL: SVERIF-FIX-R3-3-DOCS-AND-D7
TITLE: Unitsglue SVERIF: Close the documentation and tolerance statements
SIZE: m
DEPENDS_ON: none
TEXT: Findings D6.1, D6.2, D6.4, D6.5, D6.6, D7.3 and the SKIPPED D1.13, D6.3 (external inventories not supplied) and D7.7 (gate stops at the Wine step). Complete the per-item units/range/rounding checklist and the tolerance audit; retry the SKIPPED statements when the input exists.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public item, when documentation is audited, then D6.1-D6.6 map to a named item with a compiling example or a named gap.
2. Given the gate runs where the Wine harness can start, when it ends, then D7.7 is yes and D7.3 is checked against the row tolerance.
