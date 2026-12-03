Review the generator refactor and remove excess helper functions without changing arithmetic or output.
Keep fixture files byte-identical; update only the generator hash in MANIFEST.
Run focused lint and fixture checks, then the declared project gate.
The existing refactor passes Ruff. Replaced the prefix callback with a direct formatter and combined expression checks into one Rust test, removing three function definitions.
