Read PLAN.md and repository instructions, then inspect current dependency statements in README.md and Rust crate docs.
Confirm how ricemath-core is used from allowed source files before wording the correction.
Change only present Rust crate claims; preserve historic release and other-language package statements.
Run focused documentation/source checks and the relevant gate step without invoking the full gate.
Confirmed the two active false claims: the README feature line and the README 0.1.0 release-history sentence; left history untouched.
Updated the active README line and added the same dependency details to src/lib.rs crate docs, based on the actual imports/re-exports.
Next I am running the README page checker and Rust doctests, then I will review the final diff and note evidence.
Focused checks passed: tools/check_pages.py reports pages correct; cargo test --offline --locked --doc -j 2 passed all 58 doctests.
Final review now checks changed paths, preserves the historic 0.1.0 text, and confirms Cargo.toml is unchanged; full gate is intentionally not run per session instructions.
