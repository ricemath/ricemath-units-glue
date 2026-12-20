The publish job lacks checkout before its version check.
I will add the specified pinned checkout as its first step.
I will verify step order and uniqueness, then run the repository gate.
Only the workflow implementation will change; this required session record is auxiliary.
The Node assertions failed before the edit and passed afterward; the workflow differs only by the checkout insertion. Action-pin validation passes, the optional wheels checker is absent, and the full gate is running.
- 2026-12-20T18:28:59Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-3bb464b363df48dab4183ffe09f8f7c6.md.
Gate workflow checks, formatting, Clippy, C lint, and JavaScript/Python/shell lint passed; Rust tests are progressing. No implementation changes beyond the one workflow line are needed.
Rust tests, documentation, and the no_std microcontroller build passed. The gate is now checking the language bindings, beginning with Go.
The gate stopped at Staticcheck because its default cache is read-only. Rerunning the unchanged gate with XDG_CACHE_HOME under /tmp to satisfy the sandbox.
The gate rerun with a writable cache passed its prerequisite and workflow checks and is progressing through C lint. Repository configuration remains unchanged.
The writable cache resolved the Staticcheck failure; Go lint reports zero issues. Rust and no_std checks passed again, and Go tests are running.
Go race tests and benchmarks passed. The gate is building its supported Go targets before continuing to other bindings.
The gate rerun passed Go lint, race tests, and cross builds, then failed at git archive HEAD go piped to tar: the stream was not a tar archive. Checking that archive command independently; no source changes are justified by this environment failure.
Finished: the specified checkout is the first publish step and occurs exactly once; final Node assertions and action-pin validation pass. The gate remains blocked by the independently reproduced git archive/tar failure. The required worker-notes file is the only extra file beyond the requested workflow change.
