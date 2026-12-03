Plan: add capi/tests/replay.rs only. It replays the rows of the 17 exported functions through the C functions and the core, compares bits and codes, then a 4-thread test.
Read lib.rs, tests/common and the fixtures; own spec decoder in the test (common reads below CARGO_MANIFEST_DIR).
Next: write the file, run the replay test, try one wrong binding, run tools/gate.sh.
- 2026-12-03T16:38:09Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-2bad2dae4b7e486c9aa2b5e55e361dc9.md.
- 2026-12-03T16:39:09Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: docs/worker-notes/demand-2bad2dae4b7e486c9aa2b5e55e361dc9.md.
- 2026-12-03T16:40:09Z launcher: no commit for 60 s; 270 s elapsed. Files changed so far: docs/worker-notes/demand-2bad2dae4b7e486c9aa2b5e55e361dc9.md.
