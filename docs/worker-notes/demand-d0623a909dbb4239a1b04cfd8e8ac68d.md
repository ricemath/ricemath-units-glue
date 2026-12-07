# demand-d0623a909dbb4239a1b04cfd8e8ac68d

Plan: the earlier run did steps 1-6; step 7 failed. Owner answer: exclude tests/examples that read repo files
with `"!/tests/<file>.rs"` entries in `include`, then rerun step 7 in a packed copy and record it in the checklist.
Open point: src/float.rs test module include_str!s tools/lint/baseline.txt (a source file, cannot be excluded).
- read state; release.yml exists, include list in place.
