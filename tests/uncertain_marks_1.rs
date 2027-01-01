//! Marks of the task UNITSGLUE-UNCERTAIN-REST-1: no listed function has `uncertain: to do`.
#![cfg(test)]

use std::fs;
use std::path::PathBuf;

const FUNCTIONS: [(&str, &str); 2] = [("bulk", "call_batch"), ("bulk", "call_batch_stats")];

#[test]
fn no_function_of_this_task_has_to_do() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        eprintln!("docs/number-forms/ is absent: unpacked package, nothing to check");
        return;
    }
    for (module, name) in FUNCTIONS {
        let text = fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv")))
            .unwrap_or_else(|e| panic!("{module}.tsv: {e}"));
        let line = text
            .lines()
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: line is absent"));
        let reason = line.split('\t').next_back().unwrap_or("");
        assert!(
            !reason.contains("to do"),
            "{module}::{name}: reason has `to do`"
        );
    }
}
