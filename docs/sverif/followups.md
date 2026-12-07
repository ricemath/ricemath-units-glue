KEY_TAIL: SVERIF-FIX-R2-1-CORE-NUMERIC
TITLE: Unitsglue SVERIF: Complete the remaining core numerical verification
SIZE: m
DEPENDS_ON: none
TEXT: F1: D3.2-D3.7, D3.9-D3.10, D3.17, D4.5, D4.7, D4.9, D4.16. Add fresh independent exact/numeric checks and the missing both-type boundary matrix. Preserve the 2 eps round-trip property and the existing O bounds; do not widen tolerances. Ignored tests to turn on: none; add failing regressions only when a defect is demonstrated. Include core numeric units/ranges/rounding documentation checks from D6.1-D6.5.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh generated O points, when tests/sverif.rs runs, then algebra/conversion APIs have at least three independent applicable cases each with exact fields or the specified type-specific bound.
2. Given f32/f64 boundary inputs, when tests/sverif.rs exercises scalar/apply/slice/text, then D3.2-D3.7, D3.9-D3.10 and D3.17 assert results, full error fields and unchanged slices.
3. Given fresh property inputs, when tests/sverif.rs runs, then f32/f64 round trips meet 2 eps, exact/float comparisons meet B, all overflow placements preserve slice bits, and ordered/zero-neighbor maps are nondecreasing.
4. Given core numerical public items, when the documented methods are checked and examples run, then docs/sverif/report.md records D6.1-D6.5 coverage and every remaining gap with an item name.

KEY_TAIL: SVERIF-FIX-R2-2-CORE-TEXT-AND-SOURCES
TITLE: Unitsglue SVERIF: Complete parser boundaries and source documentation checks
SIZE: m
DEPENDS_ON: none
TEXT: F1: D1.13, D3.11-D3.13, D6.1-D6.6. Complete fresh parser/lookup adverse cases, obtain permitted pinned source inventories when available, and audit public documentation by item. Record unavailable sources explicitly; do not read prohibited units libraries. Classify obsolete PLAN Later and seed notes as documentation gaps; propose precise corrections in the report without editing the plan. Ignored tests to turn on: none.
Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh grammar inputs, when tests/sverif.rs runs, then +/-99/100, nesting 8/9, leading zeros, malformed rules and all D3.13 symbols assert typed errors and byte positions.
2. Given permitted pinned source inventories, when compared with scope, then docs/sverif/report.md classifies every public name or records the specific missing input for D1.13 and D6.3.
3. Given public text/table/type items, when docs and examples are audited, then docs/sverif/report.md maps D6.1-D6.5 to named items and compiling checks or specific gaps.
4. Given obsolete binding deferrals and seed statements, when reviewed, then docs/sverif/report.md records precise proposed corrections and does not waive present D5 surfaces.
5. Given lookup/format/parser/signature APIs, when tests/sverif.rs runs, then each has at least three fresh independent exact O rows and all applicable X comparisons pass.

KEY_TAIL: SVERIF-FIX-R2-3-C-BINDING
TITLE: Unitsglue SVERIF: Complete fresh C checks and error detail audit
SIZE: m
DEPENDS_ON: none
TEXT: F1: D5.2-D5.4, D7.3 and C portion of D5.13/D6.1-D6.5. Preserve all 37 exports and explicitly classify affine-construction and nonexported batch replay exclusions. Ignored tests to turn on: none. Audit per-export output/detail write order and absence of stored error state; do not change the boundary implementation.
Files it may change: capi/tests/replay.rs, capi/tests/smoke.c, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given both C precisions and fresh independent O/X inputs, when capi/tests/replay.rs and capi/tests/smoke.c run, then all 17 operations have applicable fresh checks with exact fields or specified bounds.
2. Given all seven core error kinds and helper kinds 8-10, when capi/tests/smoke.c runs, then statuses, parameter fields, nullable detail and untouched error outputs are checked without undefined behavior.
3. Given signed i128 limit records and interleaved calls, when capi/tests/replay.rs runs, then exact fields/roles and independent details survive; docs/sverif/report.md records per-export write-order and documentation evidence.

KEY_TAIL: SVERIF-FIX-R2-4-WASM-BINDING
TITLE: Unitsglue SVERIF: Complete fresh wasm named-method and status checks
SIZE: m
DEPENDS_ON: none
TEXT: F1: D5.6-D5.7, D7.3 and wasm portion of D5.13/D6.1-D6.5. Raw-dispatch replay covers 17 functions, but only three named adapters have direct comparisons. Add the remaining named-method and fresh independent O/X checks. Ignored tests to turn on: none.
Files it may change: wasm/tests/replay.mjs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given both wasm precisions, when wasm/tests/replay.mjs runs, then every named adapter agrees with raw dispatch and fresh applicable O/X values within its bound.
2. Given statuses 1-10 and BAD_CALL=100, when wasm/tests/replay.mjs checks mappings and adverse calls, then code/input/reason/status are retained for applicable failures.
3. Given signed i128 boundary records, when wasm/tests/replay.mjs runs, then bigint fields/dimensions/roles round trip exactly and docs/sverif/report.md maps wasm documentation/examples to every public item.

KEY_TAIL: SVERIF-FIX-R2-5-GO-BINDING
TITLE: Unitsglue SVERIF: Complete fresh Go and exact-record checks
SIZE: m
DEPENDS_ON: none
TEXT: F1: D5.8, D7.3 and Go portion of D5.13/D6.1-D6.5. Existing fixture replays and typed-error checks pass. Add independent fresh checks and complete the documentation inventory. Ignored tests to turn on: none.
Files it may change: go/replay_test.go, go/unit_test.go, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given both Go Float types, when go/replay_test.go runs, then all 17 functions have applicable fresh independent O/X checks with exact fields or stated bounds.
2. Given signed i128 boundary records, when go/unit_test.go runs, then rational/unit/conversion/prefix/argument fields and role values remain exact.
3. Given Go public items, when documentation/examples are traced, then docs/sverif/report.md records units, range, failure, precision and compiling-example evidence per item.

KEY_TAIL: SVERIF-FIX-R2-6-CTYPES-BINDING
TITLE: Unitsglue SVERIF: Complete fresh ctypes exception and record checks
SIZE: m
DEPENDS_ON: none
TEXT: F1: D5.11-D5.12, D7.3 and ctypes portion of D5.13/D6.1-D6.5. Existing replay covers all 17 ordinary/_f32 names; add independent fresh numerical checks and the complete exception/inheritance/detail/library-missing matrix. Ignored tests to turn on: none. Use Rust or C tests for new criteria in this project; existing Python gate replay may be invoked without adding Python tests.
Files it may change: capi/tests/replay.rs, capi/tests/smoke.c, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given ordinary and _f32 ctypes entry points, when a Rust test in capi/tests/replay.rs invokes the binding checker, then all 17 functions have applicable fresh independent O/X comparisons.
2. Given ten exception kinds and library-loading failure, when a Rust test in capi/tests/replay.rs invokes controlled binding checks, then classes, inheritance and native detail fields match without modifying the implementation.
3. Given signed i128 limit records and ctypes public items, when the Rust-driven binding checker runs, then exact fields/roles survive and docs/sverif/report.md records per-item documentation/example evidence.
