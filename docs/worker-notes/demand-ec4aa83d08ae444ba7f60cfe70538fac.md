Run start: fixing gate failure in tests/wheel_licences.rs (packaged crate lacks .github/ and tools/).
Plan: make the repo-file tests skip or read from workspace root only when outside the unpacked package; check Cargo.toml exclude/include.
Added !/tests/wheel_licences.rs to Cargo.toml include (same as other repo-reading tests). Running focused test.
