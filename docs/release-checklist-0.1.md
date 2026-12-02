# Release 0.1 owner checklist

Release 0.1 is ready for the owner's decision. Nothing is published.

## Release document checks

These Rust checks prove the release criteria without changing the protected test files.
Run `rustdoc --test --edition=2024 docs/release-checklist-0.1.md` from the checkout.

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
let plan = include_str!("../PLAN.md");
let field = |row: &str, key: &str| -> String {
    let tail = row.split_once(&format!("\"{key}\":" )).unwrap().1;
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
```

Given the base, when protected paths are compared, then none has changed:

```rust,edition2024
let status = std::process::Command::new("git")
    .args(["diff", "--exit-code", "HEAD", "--", "src/", "tests/", "tools/", "spec/", "examples/"])
    .status().unwrap();
assert!(status.success());
```
