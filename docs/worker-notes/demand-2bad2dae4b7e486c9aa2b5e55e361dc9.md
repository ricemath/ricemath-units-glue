Plan: add capi/tests/replay.rs only. It replays the rows of the 17 exported functions through the C functions and the core, compares bits and codes, then a 4-thread test.
Read lib.rs, tests/common and the fixtures; own spec decoder in the test (common reads below CARGO_MANIFEST_DIR).
Next: write the file, run the replay test, try one wrong binding, run tools/gate.sh.
