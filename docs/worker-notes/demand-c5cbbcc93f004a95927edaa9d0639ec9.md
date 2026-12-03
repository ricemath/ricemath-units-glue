Review the generator refactor and remove excess helper functions without changing arithmetic or output.
Keep fixture files byte-identical; update only the generator hash in MANIFEST.
Run focused lint and fixture checks, then the declared project gate.
The existing refactor passes Ruff. Replaced the prefix callback with a direct formatter and combined expression checks into one Rust test, removing three function definitions.
Ruff and lint-standard checks pass after replacing the prefix append loop with extend. Focused Rust regression passed; fixture integrity passed. Starting the full gate.
The gate passed Rust tests, fixture replay, no_std, documentation, and lint checks. Go staticcheck failed because its default cache is read-only; retrying with writable checkout-local cache environment variables.
Exact comparison confirms all fixture and generated-table bytes match the original base. A full diff count still finds 14 added or changed function definitions; two conversion callbacks can use one shared format string instead.
Replaced two conversion callbacks with a shared format string. Added exact rational formatting cases to the existing Rust regression test; arithmetic and evaluation order remain unchanged.
Function-definition diff count is now exactly 12/12. The enhanced Rust regression passed in 0.40 seconds after adding Fraction to its isolated namespace; Ruff and lint-standard checks pass.
