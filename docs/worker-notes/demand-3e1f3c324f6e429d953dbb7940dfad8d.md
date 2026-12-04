# UNITSGLUE-EXCEL-3 review fix

Review failed because `tools/gate.sh` exits 1 on clang-tidy in `excel-xll/` (unused `corecrt.h`, concise `#ifndef`). Owner R5(e) allows lint-only fixes in those files, no behaviour change.

Plan: read AGENTS.md and PLAN.md, confirm the excel add-in files are already in place, apply the include-cleaner and preprocessor lint fixes, then rerun `tools/gate.sh`.
