# UNITSGLUE-EXCEL-3 review fix

Review failed because `tools/gate.sh` exits 1 on clang-tidy in `excel-xll/` (unused `corecrt.h`, concise `#ifndef`). Owner R5(e) allows lint-only fixes in those files, no behaviour change.

Plan: read AGENTS.md and PLAN.md, confirm the excel add-in files are already in place, apply the include-cleaner and preprocessor lint fixes, then rerun `tools/gate.sh`.

Removed unused `#include <corecrt.h>` from `excel-xll/src/xll.c` and `excel-xll/tests/harness.c`. Rewrote `#if !defined(_WIN64)` as `#ifndef _WIN64` in `excel-xll/src/xll_abi.h`. Local clang-tidy exits 0. Mingw compile and cppcheck pass.

`tools/gate.sh` reached Go staticcheck and exited 1: it cannot create files in `~/.cache/staticcheck` (permission denied). Retry with `XDG_CACHE_HOME=/tmp/unitsglue-xdg` passed staticcheck, Go, and Perl syntax, then the 20 minute tool timeout killed it during `prove`.

XLL clang-tidy with the gate flags exits 0 after the include and `#ifndef` fixes. Mingw `-Werror` compile and cppcheck pass. `functions.json` has 17 ids. Excel steps passed: functions-json --check, tsc, eslint, prettier, check-manifest, 15 node tests, and the add-in build.

Stopping. Full `tools/gate.sh` did not print GATE GREEN here: the default staticcheck cache is not writable in this sandbox, and a retry with `XDG_CACHE_HOME` was killed at the 20 minute tool limit during Perl prove. The windows rust target is absent, so the gate skips the XLL clang-tidy step; that step was run directly and exits 0.
- 2026-12-04T14:39:52Z launcher: no commit for 60 s; 92 s elapsed. Files changed so far: docs/worker-notes/demand-3e1f3c324f6e429d953dbb7940dfad8d.md.
- 2026-12-04T14:41:54Z launcher: no commit for 60 s; 214 s elapsed. Files changed so far: docs/worker-notes/demand-3e1f3c324f6e429d953dbb7940dfad8d.md, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/harness.c.
- 2026-12-04T14:44:01Z launcher: no commit for 65 s; 341 s elapsed. Files changed so far: docs/worker-notes/demand-3e1f3c324f6e429d953dbb7940dfad8d.md, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/harness.c.
- 2026-12-04T14:45:02Z launcher: no commit for 61 s; 402 s elapsed. Files changed so far: docs/worker-notes/demand-3e1f3c324f6e429d953dbb7940dfad8d.md, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/harness.c.
- 2026-12-04T14:46:03Z launcher: no commit for 60 s; 463 s elapsed. Files changed so far: docs/worker-notes/demand-3e1f3c324f6e429d953dbb7940dfad8d.md, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/harness.c.
- 2026-12-04T14:48:04Z launcher: no commit for 60 s; 584 s elapsed. Files changed so far: docs/worker-notes/demand-3e1f3c324f6e429d953dbb7940dfad8d.md, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/harness.c.
- 2026-12-04T14:49:06Z launcher: no commit for 60 s; 646 s elapsed. Files changed so far: docs/worker-notes/demand-3e1f3c324f6e429d953dbb7940dfad8d.md, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/harness.c.
- 2026-12-04T14:50:07Z launcher: no commit for 60 s; 707 s elapsed. Files changed so far: docs/worker-notes/demand-3e1f3c324f6e429d953dbb7940dfad8d.md, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/harness.c.
- 2026-12-04T14:51:10Z launcher: no commit for 61 s; 770 s elapsed. Files changed so far: docs/worker-notes/demand-3e1f3c324f6e429d953dbb7940dfad8d.md, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/harness.c.
- 2026-12-04T14:52:11Z launcher: no commit for 60 s; 831 s elapsed. Files changed so far: docs/worker-notes/demand-3e1f3c324f6e429d953dbb7940dfad8d.md, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/harness.c.
- 2026-12-04T14:53:11Z launcher: no commit for 60 s; 891 s elapsed. Files changed so far: docs/worker-notes/demand-3e1f3c324f6e429d953dbb7940dfad8d.md, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/harness.c.
- 2026-12-04T14:54:52Z launcher: no commit for 60 s; 992 s elapsed. Files changed so far: docs/worker-notes/demand-3e1f3c324f6e429d953dbb7940dfad8d.md, excel-xll/src/xll.c, excel-xll/src/xll_abi.h, excel-xll/tests/harness.c.
