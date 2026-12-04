I will inspect the existing XLL implementation and reproduce the retained LoadLibrary failure.
I will keep changes within the authorized XLL files, apart from this required work record.
I will correct the loader cause, preserve the fixture replay criteria, and run focused checks and the declared gate.
The retained implementation has all 17 registrations and transcript replay; the gate is running. I am checking whether Windows path resolution, rather than an absent export, causes error 126.
Added GetFullPathNameW before LoadLibraryW and built the cross-target library. Comparing the original and corrected harnesses against the same XLL to establish a regression result.
The first manual link used the fallback libraries and failed on Rust synchronization symbols; rebuilt using the actual native-static-libs list. Core std and no_std tests in the full gate pass.
Wine still tries the protected /run/user/1000/wine path despite temporary runtime variables. The DLL import list includes libgcc_s_seh-1.dll; checking this dependency while finding a sandbox-compatible test invocation.
The full gate stopped at staticcheck writing a protected cache; restarted with XDG_CACHE_HOME inside target. Wine runtime writes are also sandbox-blocked; investigating a test-only runtime accommodation without changing the gate or services.
The harness now resolves a fully qualified Windows path before loading. Focused cross-compilation succeeds with the native Rust link libraries. Running the exact XLL lint commands separately while the full gate continues.
The cache-adjusted gate passes Go static analysis with zero issues. Wine cannot create its required runtime directory in this sandbox, and user namespaces are unavailable; preserving the gate and recording that runtime validation may need the factory host.
Added fileapi.h as required by include-cleaner for GetFullPathNameW; rerunning focused cross-build and lint. Native transcript generation succeeds with 3662 rows, of which 2186 are XLL replay candidates (not a claim of replay success).
The retained review fix is confined to harness path normalization and its direct Windows header. No gate, fixture, runtime registration, or API behavior changes were made in this attempt; waiting for the full gate to reach XLL validation.
Focused XLL cross-compilation, clang-tidy, and cppcheck now all exit zero. The cache-adjusted full gate is still in Go cross-builds; wine execution remains blocked by the protected runtime directory.
Go cross-builds completed; the full gate has advanced to Perl checks. Focused XLL lint remains green, and the only source edit in this attempt is the harness path resolution fix plus fileapi.h.
The gate continues through Perl lint; no further implementation changes are needed for the path fix. Runtime replay must still be checked where Wine can create its runtime directory.
- 2026-12-04T14:23:03Z launcher: no commit for 60 s; 456 s elapsed. Files changed so far: docs/worker-notes/demand-fed61241a93d4e0586ea7cdb4b6b6a15.md, excel-xll/tests/harness.c.
The gate passed all 8305 Perl tests, 943 C smoke checks, WebAssembly replay of 3662 rows with equal bits, and 3135 Python binding tests. MATLAB validation is now running; the XLL runtime restriction remains unchanged.
