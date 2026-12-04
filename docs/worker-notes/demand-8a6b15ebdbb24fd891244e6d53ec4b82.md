Implement the Python thread checks, executable example, and user documentation in the assigned paths.
Read the plan and existing replay helpers to preserve the fixture and API contracts.
Verify the example against the C documentation and run focused Python checks followed by the project gate.
Leave git writes and publication to the launcher.
Added tests first; collection needs the local C library, so building it before checking the expected missing-document failure.
- 2026-12-04T00:37:28Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-8a6b15ebdbb24fd891244e6d53ec4b82.md, python/tests/test_example.py, python/tests/test_threads.py.
Confirmed both documentation tests fail before the guide exists; added the example and guide, capturing expected output from a real run. Added only the requested release-document lines.
The gate's --select ALL overrides configured ignores and reports pre-existing Python lint diagnostics; the declared config alone passes after splitting one assertion. Running the complete Python suite next.
All 3,135 Python tests pass in 3.02 s; the thread test takes 1.13 s. Full gate is running; existing test_replay.py also fails the formatting check, outside this row's allowed paths.
The gate stopped at staticcheck's read-only external cache after Rust checks passed; rerunning with XDG_CACHE_HOME inside target/ to keep tool caches writable without source changes.
Kept new scripts compatible with the gate's stricter --select ALL invocation; all new-file ruff and formatting checks pass. The cache-local rerun has passed Go lint and race checks.
Final source checks pass and all 3,135 Python tests pass again (6.34 s while the gate runs); no changes outside the named deliverables and required worker notes. Waiting for remaining cross-build gate steps.
Completed: cache-local tools/gate.sh exited 0 with last line GATE GREEN; all 3,135 Python tests passed in 3.04 s. New scripts pass strict ruff and formatting; the gate still reports six pre-existing lint findings in protected test_replay.py and continues. No git writes or publication performed.
