I will inspect the existing mutation tests and documentation against the task criteria.
I will run the focused C library tests, then the declared project gate.
I will investigate the retained gate failures within the authorized scope and record verification limits.
The existing test covers independent integer halves; OR-to-XOR is equivalent because the halves have disjoint bits. I started the focused test and a fresh gate with a checkout-local cache.
The focused independent_integer_halves_match_core test passed in 0.00 seconds. Existing private tests cover text capacities and UTF-8 truncation; no test or production change is indicated so far.
The gate passed fixture checks, formatting, Clippy, and C/JavaScript/Python lint; workspace tests are running. I will retain production code unchanged and use the gate result to update the validation document.
- 2026-12-04T18:59:03Z launcher: no commit for 60 s; 190 s elapsed. Files changed so far: docs/worker-notes/demand-29fd9bbccb784632b4bf3b2bcf5e8c97.md.
All workspace tests and doctests passed, including the new C API test at 0.00 seconds; the validation report matches. The gate is now checking no_std before the language ports.
- 2026-12-04T19:00:38Z launcher: no commit for 60 s; 285 s elapsed. Files changed so far: docs/worker-notes/demand-29fd9bbccb784632b4bf3b2bcf5e8c97.md.
The no_std tests, documentation, microcontroller build, and Go lint passed. golangci-lint reported 0 issues, so the retained parallel-lock failure did not reproduce; the gate continues toward Wine.
Go race tests passed; the gate is building its cross-platform variants. No source changes are warranted by the checks so far.
Go cross-builds passed and the gate reached Perl syntax and lint checks. I am waiting for the XLL harness outcome before changing the validation account.
Perl syntax, lint, and formatting passed; Perl tests are running. The task test and equivalent-mutant proof remain unchanged because no fault has been found in them.
- 2026-12-04T19:05:14Z launcher: no commit for 60 s; 560 s elapsed. Files changed so far: docs/worker-notes/demand-29fd9bbccb784632b4bf3b2bcf5e8c97.md.
All 8,305 Perl tests and 943 C smoke checks passed; static/shared C examples matched the document. The gate is checking WebAssembly and the remaining wrappers next.
WebAssembly replay, 3,135 Python tests, and MATLAB replay passed. The gate reached Excel checks; the XLL build and Wine harness are next.
The full tools/gate.sh run exited 0 and ended GATE GREEN. XLL checks used the gate's declared skip because the Windows Rust target is absent; Go lint passed. I will record this limit and rerun the mutation sweep with two jobs.
Updated the mutation document with the successful gate and explicit XLL skip. The fresh mutation sweep found 75 mutants and its unmutated baseline passed; mutation classifications are next.
The fresh sweep reproduced the copy_text delete-! timeout with its automatic 20-second test limit. Its loop can remain at zero forever; production code stays unchanged as required.
- 2026-12-04T19:09:55Z launcher: no commit for 60 s; 842 s elapsed. Files changed so far: docs/mutants/capi-4-get.md, docs/worker-notes/demand-29fd9bbccb784632b4bf3b2bcf5e8c97.md.
The sweep reproduced the get OR-to-XOR survivor, matching the documented disjoint-bit equivalence. No additional survivor has been reported so far; I will record the final counts and rerun the gate after the sweep.
The sweep finished in three minutes: 75 tested, 62 caught, 11 unviable, one equivalent survivor, one documented timeout (exit 3). Updated the validation account and will run the final gate without changing its checks.
The post-sweep gate passed Rust checks and Go lint/tests again and reached Perl. Only the validation document and this required worker record have changed.
- 2026-12-04T19:12:58Z launcher: no commit for 60 s; 1025 s elapsed. Files changed so far: docs/mutants/capi-4-get.md, docs/worker-notes/demand-29fd9bbccb784632b4bf3b2bcf5e8c97.md.
The final gate passed Perl lint and formatting and is running Perl tests. No new failure has appeared.
The final gate again passed Perl, C, WebAssembly, Python, and MATLAB checks and reached Excel. I will finish after confirming its exit status and final line.
Finished: the post-sweep tools/gate.sh run exited 0 with final line GATE GREEN; Go lint passed and XLL stages skipped the absent Windows Rust target. The document records both the green verification and the unverified Wine finding; production code and tests remain unchanged.
