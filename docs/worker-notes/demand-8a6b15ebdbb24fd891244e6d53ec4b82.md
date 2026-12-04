Fix the reported pyright access to the Python public API export list.
Read repository rules and the existing example test before changing code.
Keep the fix focused, run relevant Python checks, then run the declared project gate.
Changed the API coverage test to read the dynamically populated __all__ from the module namespace.
Full Python lint found pre-existing test_replay.py errors outside the allowed paths; checking the focused file and full gate next.
Focused pyright and ruff checks pass; all 3135 Python tests pass in 3.95 seconds.
Gate stopped at Go staticcheck because its default cache is read-only; retrying with a writable build cache.
Writable cache retry passed Go static analysis and race tests; gate continues through the remaining language checks.
Finished: pyright reports zero errors; focused ruff checks pass; 3135 Python tests pass; gate exits 0 with GATE GREEN using a writable cache. Existing test_replay.py ruff diagnostics remain outside scope.
