# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, decisions D-U1 to D-U9, design points G1 to G8, fixture
layout, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md`. To add a source: check its licence, then add a row to
   `PROVENANCE.md` first.
   Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
2. The crate holds exact unit definitions (the stated definitions of the SI and NIST SP 811, as
   commonly known) and the units that the specs of other ricemath crates state. No property data of a
   fluid or a material. Numbers in tests and docs are test numbers.
3. Do not read, download, run or copy the code of another units library (pint, astropy.units,
   sympy.physics.units, uom and others). `scipy.constants` is called by the generator for route X
   values only; its source is not read.
4. Write the Rust code new from the definitions, the grammar and the method in the spec and the stub
   doc.
5. Dependencies of the library: `libm` only. No other dependency, no dev-dependency and no other ricemath
   crate without the owner's approval. Tests may call `libm`.
   Owner exception 2026-12-25: the library may also depend on the shared number crate (alias `num_core`): the
   checked copy in `vendor/generated/num-core/`, written only by the factory import step, with
   `[patch.crates-io]` until version 0.1.3 is published, then its registry version. No other dependency.
6. Code and comments name no build box, no person other than the copyright holder and the authors of cited
   sources, and no development branch.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) and the generated tables (`src/generated/`) are made by
   `tools/glue/gen_signatures.py` and `tools/oracle/gen_fixtures.py` from the definitions in
   `tools/oracle/formulas.py`. Never type a fixture value or a table row.
2. Rows may not change `tests/fixtures/`, `src/generated/`, `tools/` or `tests/common/`. If a fixture looks wrong, or a
   tolerance cannot be met with a correct method, report it in the commit message as `PLAN.md` ("Fixture
   rule for the rows") says. Do not "fix" the fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file, each generated table and each
   generator source.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. A validation route must not call the code under test. Route O and route S (Python `Fraction` and
   mpmath) and route X (`scipy.constants`) share no code with the crate. Route P is in the test files.
5. The fixture header names the generator, its version, the Python, mpmath, numpy and scipy
   versions, the date and the rules. The tolerance of each row is in the row. The argument layout of each function is in
   `PLAN.md`, section "Fixture layout"; the decoders are in `tests/common/mod.rs`.
6. The generators need mpmath, numpy, scipy (the oracle environment) and PyYAML (the signature
   generator). The gate does not run them and needs none of them.

## 3. One file set per row

1. A function row edits only its own module file(s) (`src/<module>.rs`), makes its own test file(s)
   (`tests/<module>.rs`) and edits its own spec file(s) (`spec/<module>.yaml`). It edits no other file:
   not `src/lib.rs`, `src/float.rs`, `src/error.rs`, `src/rational.rs`, `src/dimension.rs`,
   `src/unit.rs`, `src/table.rs`, `src/generated/`, the seed module `src/algebra.rs`, `tests/common/`,
   `tools/`, `README.md`, `CHANGELOG.md`, `PLAN.md` or `Cargo.toml`. It may call the crate-internal
   helpers of those files (`crate::error::invalid`, `crate::error::too_large`,
   `crate::error::not_finite`, `Unit::from_parts`) and their public items.
2. The stub module doc gives the signatures, the input rules and the method. Keep them exactly.
3. When the functions of a spec exist, set `status: implemented` in it. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no
   `#[allow]` of a lint, no `todo!()`, no `unimplemented!()`, no allocation in `src/`.
   Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary and the WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate keeps `#![forbid(unsafe_code)]`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in
   the repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the row
   that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. Unit tests inside `src/` also run in the no_std mode: they use the `Float` trait or `libm`, not the
   float methods of `std`. Test files in `tests/` may use `std`. Library code does not index slices
   (`indexing_slicing`): use iterators, `get`, or fixed arrays with constant indices.
9. This repository has no Python tests. Prove each criterion of a row with Rust tests.

## 4. Citation rule

0. A new public function comes with its entry in `docs/bibliography/functions.toml` and its method section in
   `docs/methods/`. `tools/bibliography.py --check` (in the gate) fails without them; `--write` makes the
   generated files (see `docs/bibliography/README.md`). Write "the formula is published in ...", never that a
   paper makes a work public domain.

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, table, DOI or locator that you did not read. A missing
   locator is written `missing`. In the seed every citation is `read: none`.

## 5. Lint standard v1

1. This crate follows lint standard v1 (`tools/lint/`): the lint tables of `Cargo.toml`,
   `.cargo/config.toml`, `tools/lint/clippy.toml`, `tools/lint/ruff.toml` and the checker
   `tools/lint/check_lints.py`. New code passes it. No row weakens `tools/lint/` or the lint tables.
2. An exception is an item-level `#[expect(<lint>, reason = "...")]`, never `#[allow]`. Each exception is
   counted in `tools/lint/baseline.txt` (today: `src/float.rs 1`, the f64 to f32 narrowing). A row that
   adds an exception changes its count in the same commit; the aim is an empty baseline.
3. Python files have no `# noqa`. Python exceptions are pairs in `tools/lint/ruff-baseline.toml` (today:
   34 pairs: `tools/lint/check_lints.py` S603, the call of ruff, and the docstring, annotation and
   message pairs of the generators). A row does not add a pair.

## 6. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing. All float math that is
   not plain IEEE arithmetic goes through `libm` (through the `Float` trait).
3. Every public function has a spec in `spec/` with the routes O, X and P, all three tested through
   `tests/common/` and the test file of the spec.
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked` and checks all required programs, Rust targets and language modules before its first step.
   Missing prerequisites print `MISSING TOOL: name` and fail with exit code 1.
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's
   tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.
8. The Perl dist `perl/` (Math::RiceMath::UnitsGlue) is a pure-Perl port with no runtime dependency outside the Perl core (tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.

9. The MATLAB/Octave functions (`ricemath.unitsglue`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

10. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `UNITSGLUE`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

11. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

12. Java rows edit `java/`, `tools/gate.sh`, this file-set rule and the user pages and page checker. Java uses the final Java 22 FFM API with no third-party dependency. Tests are plain Java main programs, with strict javac and javadoc checks in the gate.
13. C# rows edit `csharp/`, `tools/gate.sh`, this file-set rule and the user pages and page checker. C# targets net10.0 with source-generated P/Invoke and no third-party package. Tests are a console program with a non-zero exit code on failure; the gate restores with no package source.
14. Kotlin rows edit `kotlin/`, `tools/kotlin_gate.sh`, `tools/gate.sh`, `docs/language-coverage.md` and the user pages. `kotlin/` is a thin layer over the Java package: no calculation and no native call. Its tests are `kotlin/src/test/kotlin/TestMain.kt` (coverage, replay, errors, page) and run in the gate step "Kotlin". `kotlin/examples/` holds the example that `kotlin/README.md` shows.
15. PHP rows edit `php/`, `tools/php_gate.sh`, `tools/gen_php.py`, `tools/gate.sh`, `docs/language-coverage.md` and the user pages. `php/` is a PHP 8.2 package (`ext-ffi` only, strict types) over the C library; run it with `php -d ffi.enable=1`. The gate step "PHP" runs `tools/php_gate.sh`; a missing `php` is an error, never SKIPPED.
    - `php/src/`: the classes, namespace `RiceMath\UnitsGlue`; `php/src/declarations.h` is made by `tools/gen_php.py` from the C header (never edit by hand).
    - `php/tests/`: plain programs (coverage, binding, replay, errors, loader, page) that exit 1 on a failure.
    - `php/examples/`: the example that `php/README.md` shows.
    - `php/lib/`: the place for the C library of the loader; the build output is not committed.
16. Swift rows edit `swift/`, `tools/swift_gate.sh`, `tools/check_swift_page.py`, `tools/gate.sh`, `docs/language-coverage.md` and the user pages. `swift/` is a Swift 6 package (tools version 6.0, no dependency, no `unsafeFlags`) over the C library through the system library target `CRiceMathUnitsGlue`; its XCTest tests are in `swift/tests/RiceMathUnitsGlueTests/` (coverage, replay, errors, threads), run in the gate step "Swift" with a skipped test or zero executed tests as a failure; `swift/Sources/RiceMathUnitsGlueExample/` holds the example that `swift/README.md` shows. The build folder `swift/.build/` is never committed (build output goes to `target/swift`).
17. Visual Basic rows edit `vb/` (`vb/example/`, `vb/tests/`, `vb/Directory.Build.props`, `vb/README.md`), `tools/vb_gate.sh`, `tools/gate.sh` and the user pages. Visual Basic has no wrapper of its own: it references `csharp/src/RiceMath.UnitsGlue.csproj`. The tests are a plain program (no test package); build output stays in `target/vb/`.

## 7. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, decisions, design points, ranges, routes, rows, later work |
| `src/float.rs`, `src/error.rs`, `src/rational.rs`, `src/dimension.rs`, `src/unit.rs`, `src/table.rs` | The shared API: the float trait, the error type, exact rationals, the dimension type, the unit type, the row types of the tables (seed; rows do not edit) |
| `src/generated/` | The unit table, the prefix table, the powers of pi and the spec-signature table (generated; rows do not edit) |
| `src/algebra.rs` | The seed module: the unit algebra; the model for a function, its docs and its tests |
| `src/<module>.rs` | One module per row; the stub doc names its row, signatures, input rules and method |
| `tests/common/` | Fixture reader and replay helper (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values (`values.tsv`, `values_f32.tsv`, `exact.tsv`) and their MANIFEST |
| `tools/oracle/` | The oracle (Python `Fraction`, mpmath), the Rust literal writer, the fixture generator (route X with scipy.constants, the float mirror with numpy) |
| `tools/glue/` | The spec-signature generator and its extracted rows (`signatures.tsv`) |
| `tools/lint/` | Lint standard v1 |
| `spec/` | One spec per module |
| `docs/` | Generated reports (made by rows) |

14. The LibreOffice extension `libreoffice/` (Python over ctypes, no dependency) is made by `tools/gen_libreoffice.py` (never edit `libreoffice/generated/` by hand) and `tools/build_oxt.py`; its rows edit `libreoffice/`, those two tools, `tests/libreoffice.rs` and the LibreOffice steps of `tools/gate.sh`. The Calc test requires `soffice` and `unopkg`; a missing program fails the gate with `MISSING TOOL: name`.

## C library error details

The last argument of a C function is `detail` (`rm_unitsglue_error_detail *`); it may be null.
The fixed functions (`error_kind`, `error_kind_name`, `version`) have no `detail`.
`Fault` holds one failure; `finish` returns the code and writes `detail` once (all zero on success).
Write order: the output first (only on success), then `detail`; an error leaves the output unchanged.
Field rule: `field` is the C parameter name of the core error name; no match gives the kind alone.
No stored state: no thread-local, no last error, no allocation.

## 6. Ada library (`ada/`)

1. An Ada row edits only `ada/` and its own spec files. `tools/gate.sh` already holds every Ada step; an Ada row does not edit it.
2. The crate is `ricemath_units_glue` (Ada 2022). An error is a value, not an exception. Keep the checks, the order and the texts of `src/`.
3. A lint exception is a `pragma Warnings` or `pragma Annotate` with a one-line reason in the same place. Never switch a check off in `ada/ricemath_units_glue.gpr` or `ada/gnatcheck.rules`. A unit with float arithmetic uses `SPARK_Mode => Off` with a one-line reason.
4. Build files go to `target/ada` through `RICEMATH_ADA_OBJ`. A build leaves no file under `ada/`.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.
A Rust test that reads a joined file gets the text at run time from `python3 -I tools/parts.py --show NAME` (`std::process::Command`, `current_dir` `CARGO_MANIFEST_DIR`); never `include_str!` and never `read_to_string` of a joined file, because `cargo test --offline` must pass in a fresh clone where `tools/parts.py --write` never ran. A test that reads files outside of the package gets a line `"!/tests/NAME.rs"` in `include` of Cargo.toml when it cannot pass in the package.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not have
the file, `git rm` it), then run the same command. Never join both sides: this brings back lines of
finished functions.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal.
A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
