I will inspect the C API mutation sites and the repository constraints.
I will add tests only where the listed mutations have observable effects, and document equivalent mutations.
I will run focused Rust tests, manual mutation checks if cargo-mutants is unavailable, and the project gate.
The I128 OR-to-XOR mutant is equivalent because the operands occupy disjoint bit halves; the copy_text negation deletion can loop forever at zero, while the original terminates. Existing UTF-8 boundary tests cover that helper. The first scan could not create a missing target parent; I created it and restarted with the repository-required two workers.
Focused C API tests passed (34 tests, including existing split-integer and UTF-8 boundary coverage). The mutation baseline passed and the 75-mutant scan is running; no production code changes are needed for the equivalent survivor.
Existing mutants_4_get already exercises independently varied limbs against the core through the export, so duplicating it adds no coverage. The report cites that test and classifies the sole survivor as equivalent; the full scan continues.
The scan reproduced TIMEOUT at copy_text line 109 (delete !), with its automatic 20-second test limit. The report explains why the mutated loop can stall at zero; production code remains unchanged.
The scan reproduced MISSED at RmUnitsglueI128::get line 219 (OR to XOR), matching the documented equivalence proof. Waiting for the remaining classifications before the required repeat scan and gate.
Initial scan completed in three minutes: 62 caught, 11 unviable, one equivalent MISSED and one documented TIMEOUT (exit 3). Starting the requested repeat scan before the gate.
The repeat scan baseline passed. The report records the initial counts and why no additional test can distinguish the surviving mutation; next is the project gate after the repeat scan finishes.
The repeat scan reproduced the same copy_text TIMEOUT and is continuing through the remaining mutations. Only the mutation report and required worker notes are new files.
Repeat scan finished with identical counts and locations (exit 3). Starting the declared tools/gate.sh with cache storage inside target, following the existing repository validation practice.
Gate passed fixture integrity, specs, rustdoc checks, formatting, Rust clippy, C lint and the available script lints; workspace tests are running. Diff checks are clean and only the report and required notes changed.
- 2026-12-04T22:06:01Z launcher: no commit for 60 s; 546 s elapsed. Files changed so far: docs/mutants/capi-5-get.md, docs/worker-notes/demand-fecbd91716fb46b68ba8fa7d2a234897.md.
Workspace tests, validation-report comparison, host no_std tests, docs and the microcontroller build passed. Gate has advanced to the language-port checks; no implementation changes are required.
Go formatting, static analysis (0 issues), race tests and benchmark checks passed. Gate is now running Go cross builds before the remaining binding checks.
Go cross builds are still running without diagnostics. Waiting for the existing gate rather than starting duplicate builds.
Go cross builds passed. Perl syntax and static analysis passed; the gate continues through Perl formatting and tests.
Perl passed all 8,305 checks. C header generation/ABI checks, 943 smoke checks and both linkage examples passed; WebAssembly build and type checks passed, with remaining binding checks running.
- 2026-12-04T22:11:36Z launcher: no commit for 60 s; 881 s elapsed. Files changed so far: docs/mutants/capi-5-get.md, docs/worker-notes/demand-fecbd91716fb46b68ba8fa7d2a234897.md.
WebAssembly replay matched 3,662 rows, Python binding tests passed 3,135 cases, and MATLAB replay matched 3,662 rows with zero differences. Gate has reached Excel checks.
Gate passed Excel and XLL build/lint but Wine failed creating runtime storage under read-only /run/user/1000. I will use a writable XDG_RUNTIME_DIR under target, check the harness, and rerun the unchanged gate; no protected files will be modified.
Setting XDG_RUNTIME_DIR and then TMPDIR under target did not redirect Wine: each harness retry failed on the same read-only /run/user/1000 path. Gate cannot end green here; all earlier steps passed, including XLL build and lint. The report records this limitation without changing or skipping any checks.
Finished: documented one equivalent survivor and the potentially infinite mutated copy_text loop; both 75-mutant scans matched, focused and workspace tests passed. Only the XLL Wine harness remains blocked by this environment, and no production code or tests changed.
