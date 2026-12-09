# Release 0.1 owner checklist

Release 0.1 is ready for the owner's decision. Nothing is on crates.io yet.
This row keeps `publish = false`; the commands below are owner steps, not commands run by this row.

## First publish (owner only)

1. Confirm the crate name and scope against plan row MEAS-2. Release 0.1 provides runtime unit glue;
   the `uom` feature and Python pint adapter remain later work (PLAN.md D-U1).
2. Review the open points and package contents below; decide whether to ship fixtures and tools.
3. Remove `publish = false` from `Cargo.toml` when the owner approves the first publish.
4. Run `tools/gate.sh`; require its last line to be `GATE GREEN`.
5. Run `cargo package --offline --locked --list` and review the final file list.
6. Run `cargo publish --dry-run` and review the result.
7. Run `cargo publish`.
8. Tag the approved release `v0.1.0`.

## Package contents observed with publishing disabled

Command run for this checklist: `cargo package --offline --locked --list --allow-dirty`.
It succeeded. The `include` key of `Cargo.toml` keeps `tests/fixtures/` in the package and
leaves out `tools/` (except `tools/lint/baseline.txt`), the documents, the other language
folders and the tests that check the repository. Cargo's generated metadata
entries are included below.

- `.cargo_vcs_info.json`
- `CHANGELOG.md`
- `CITATION.cff`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PROVENANCE.md`
- `README.md`
- `src/algebra.rs`
- `src/batch.rs`
- `src/convert.rs`
- `src/dimension.rs`
- `src/error.rs`
- `src/float.rs`
- `src/format.rs`
- `src/generated/mod.rs`
- `src/generated/signatures.rs`
- `src/generated/units.rs`
- `src/lib.rs`
- `src/lookup.rs`
- `src/parse.rs`
- `src/rational.rs`
- `src/signature.rs`
- `src/table.rs`
- `src/unit.rs`
- `tests/algebra.rs`
- `tests/batch.rs`
- `tests/common/mod.rs`
- `tests/convert.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/exact.tsv`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/format.rs`
- `tests/lookup.rs`
- `tests/mutants_1_rational_parse.rs`
- `tests/mutants_2_format_unit.rs`
- `tests/mutants_3_rational_algebra.rs`
- `tests/parse.rs`
- `tests/signature.rs`
- `tests/sverif/generated/fresh_points.tsv`
- `tools/lint/baseline.txt`

Fixture sizes in this checkout (uncompressed bytes):

| File | Bytes |
|---|---:|
| `tests/fixtures/MANIFEST` | 1009 |
| `tests/fixtures/exact.tsv` | 42867 |
| `tests/fixtures/values.tsv` | 102092 |
| `tests/fixtures/values_f32.tsv` | 116520 |

Total: 262488 bytes. Archive compression and package overhead are not measured.

## crates.io package

Gate step `crates.io package: file list and size` output in this checkout:
`crates.io package: 46 files, archive 109010 bytes`.

Extra paths in the `include` list (the gate tuple `EXTRA`): `tools/lint/baseline.txt`, read by
`include_str!` in the test `narrowing_has_no_lint_exception` of `src/float.rs`. A source file
cannot be left out of the package, and this row changes no source, so the one file is included.

Files left out with a `!` entry (owner answer 2026-12-07); each checks the repository, not the
crate's functions:

- `tests/doc_examples.rs`: reads `docs/metadata.toml`, `docs/guide/` and the `Cargo.toml` that
  cargo rewrites.
- `tests/fn_docs.rs`: runs scripts under `tools/` and reads `tools/gate.sh`.
- `tests/gen_fixtures.rs`: runs the fixture generators under `tools/oracle`.
- `tests/lint_standard.rs`: runs `ruff` and the scripts of `tools/lint/`, reads `tools/gate.sh`.
- `tests/sverif.rs`: reads `docs/sverif/`, `docs/go.md` and `capi/include/ricemath_unitsglue.h`.
- `examples/validation_report.rs`: reads `docs/validation-report.json`.

Trusted publishing, owner steps after the first publish by hand:

1. crates.io, crate `ricemath-units-glue`, Settings, Trusted Publishing: add GitHub repository
   `ricemath/ricemath-units-glue-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings, Environments: create `crates-io` with required reviewers.
3. Push a tag `v<version>` that is equal to the `Cargo.toml` version. The workflow
   `.github/workflows/release.yml` publishes nothing when that version is on crates.io.

Proof of the packed files (run once, not a gate step):

- With the first include list (no extra path, no `!` entry), `cargo test --offline` in the packed
  folder failed: ``error: could not compile `ricemath-units-glue` (lib test) due to 1 previous
  error``, because `src/float.rs` reads `tools/lint/baseline.txt`.
- With the list above (one extra path, six `!` entries): NOT RUN. The session that made this
  change was not permitted to run `cargo` outside `tools/gate.sh`. The owner runs
  `cargo package --allow-dirty --offline`, copies `package/ricemath-units-glue-0.1.0/` of the
  target folder to a temporary folder outside the repository, runs `cargo test --offline` there,
  and writes the last line of each command here.

## Open points for the owner's decision

From PLAN.md, "Not measured or not done in the seed":

- SI, NIST and grammar citations remain `read: none`, with locator `missing`; no book, brochure
  or paper has been read. The signature generator records direct reading of source specs.
- The seed's missing-code/tolerance point is resolved by the implemented modules and the
  committed validation report; it is historical, not an outstanding implementation gap.
- MSRV 1.85 has no toolchain build; clippy's compatibility lint is not that build.
- There is no CI workflow or platform matrix. Speed has not been measured.
- The Python lint baseline retains 34 generator/checker pairs; reducing them is later work.

PLAN.md decisions D-U1 to D-U9 remain owner decisions; this release changes none:

- D-U1: `uom` wrappers need an approved dependency fetch; pint needs the oracle environment.
  Both integrations are deferred, so the full MEAS-2 plan row is not delivered by 0.1.
- D-U2: the `ricemath-meas` facade re-export direction remains as planned; this release does
  not implement work in that other crate.
- D-U3: confirm the IT Btu/calorie, pound mass, US liquid gallon and mechanical hp conventions.
- D-U4: confirm conventional `mmHg` versus `torr`; route X is unavailable for `mmHg`.
- D-U5: confirm rational factors times bounded integer powers of pi for angles.
- D-U6: confirm affine absolute temperatures alone and difference units in compounds.
- D-U7: confirm i128 factors/offsets, i32 dimension exponents, text exponent magnitude 99
  and at most 8 open parentheses.
- D-U8: the signature gap remains: fluid-friction's 38 specs and ht-hx's 9 specs state no units;
  they contribute zero rows. Upstream per-argument `unit` fields and regeneration are later work.
- D-U9: the five parallel function rows and dependent parser row are completed; the row-count
  decision is historical and needs no additional implementation for 0.1.

More units, decimal text factors, rational dimension exponents, language bindings and calculator
pages remain outside 0.1, as listed under PLAN.md "Later, not in 0.1".

## Release document checks

These Rust checks prove the release criteria without changing the protected test files.
Run `rustdoc --test --edition=2024 docs/release-checklist-0.1.md` from the checkout.
Set `RELEASE_BASE` to the authorized base revision to include committed changes in the path check;
without it, the check compares with HEAD.

Given the release metadata, when read, then versions agree and publishing stays disabled:

```rust,edition2024
let manifest = include_str!("../Cargo.toml");
assert!(manifest.contains("version = \"0.1.0\""));
assert!(manifest.contains("publish = false"));
assert!(include_str!("../CITATION.cff").contains("version: 0.1.0"));
assert!(include_str!("../Cargo.lock").contains(
    "name = \"ricemath-units-glue\"\nversion = \"0.1.0\""));
```

Given the report, when reading the function and accuracy tables, then all 19 functions
and both float errors match the recorded route O measurements:

```rust,edition2024
let report = include_str!("validation-report.json");
let readme = include_str!("../README.md");
let plan = include_str!("../PLAN.md").split_once("## Accuracy table").unwrap().1;
let field = |row: &str, key: &str| -> String {
    let tail = row.split_once(&format!("\"{key}\":")).unwrap().1;
    tail.split([',', '}']).next().unwrap().trim_matches('"').to_owned()
};
let mut names = std::collections::BTreeSet::new();
for row in report.lines().filter(|line| line.contains("\"name\":")) {
    let name = field(row, "name");
    let kind = field(row, "type");
    let error = if kind == "exact" { "exact".to_owned() } else { field(row, "worst") };
    names.insert(name.clone());
    for document in [readme, plan] {
        let line = document.lines().find(|line| line.starts_with(&format!("| `{name}` |"))).unwrap();
        let cells = line.split('|').map(str::trim).collect::<Vec<_>>();
        let column = if std::ptr::eq(document, readme) { 5 } else { 2 };
        let column = column + usize::from(kind == "f32");
        assert_eq!(cells.get(column).copied(), Some(error.as_str()), "{name} {kind}");
    }
}
assert_eq!(names.len(), 19);
let table = readme.split_once("| Function | Gives |").unwrap().1.split("\n\n").next().unwrap();
assert_eq!(table.lines().filter(|line| line.starts_with("| `")).count(), 19);
assert!(!plan.contains("ACCURACY:"));
```

Given the checklist, when read, then owner commands, package contents and open points exist:

```rust,edition2024
let checklist = include_str!("release-checklist-0.1.md");
let content = checklist.split_once("## Release document checks").unwrap().0;
for required in ["MEAS-2", "D-U1", "D-U8", "read: none", "1.85",
    "cargo package --offline --locked --list --allow-dirty", "cargo publish --dry-run",
    "cargo publish", "v0.1.0", "tests/fixtures/", "tools/", "bytes"] {
    assert!(content.contains(required), "missing {required}");
}
let output = std::process::Command::new("cargo")
    .args(["package", "--offline", "--locked", "--list", "--allow-dirty"])
    .output().unwrap();
assert!(output.status.success());
let listed = content.split_once("## Package contents observed").unwrap().1
    .split_once("Fixture sizes").unwrap().0;
let recorded = listed.lines().filter_map(|line| line.strip_prefix("- `"))
    .map(|line| line.trim_end_matches('`')).collect::<Vec<_>>();
assert_eq!(recorded, String::from_utf8(output.stdout).unwrap().lines().collect::<Vec<_>>());
for row in content.lines().filter(|line| line.starts_with("| `tests/fixtures/")) {
    let cells = row.split('|').map(str::trim).collect::<Vec<_>>();
    let file = cells.get(1).unwrap().trim_matches('`');
    let bytes = cells.get(2).unwrap().parse::<u64>().unwrap();
    assert_eq!(std::fs::metadata(file).unwrap().len(), bytes);
}
```

Given the base, when protected paths are compared, then none has changed:

```rust,edition2024
let base = option_env!("RELEASE_BASE").unwrap_or("HEAD");
let status = std::process::Command::new("git")
    .args(["diff", "--exit-code", base, "--", "src/", "tests/", "tools/", "spec/", "examples/"])
    .status().unwrap();
assert!(status.success());
```
