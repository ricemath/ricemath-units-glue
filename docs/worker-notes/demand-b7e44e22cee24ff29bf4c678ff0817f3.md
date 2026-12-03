Plan: write tools/gen_capi.py (reads capi/src/lib.rs, writes the C99 header), generate the header, add four gate steps before GATE GREEN.
Read lib.rs, gate.sh and ruff.toml first. Consts, structs and fixed functions are parsed from the macro lines of lib.rs.
- Done: generator, header (142 lines), gate steps; ruff with ALL rules is clean.
- Tries: a changed parameter name fails --check; an unknown kind `bogus` fails and names rm_unitsglue_root; both put back.
- Running tools/gate.sh now (also covers the symbol step and the C99/C++11 step).
- 2026-12-03T16:02:37Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: capi/include/ricemath_unitsglue.h, docs/worker-notes/demand-b7e44e22cee24ff29bf4c678ff0817f3.md, tools/gate.sh, tools/gen_capi.py.
- 2026-12-03T16:03:37Z launcher: no commit for 60 s; 300 s elapsed. Files changed so far: capi/include/ricemath_unitsglue.h, docs/worker-notes/demand-b7e44e22cee24ff29bf4c678ff0817f3.md, tools/gate.sh, tools/gen_capi.py.
- 2026-12-03T16:04:37Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: capi/include/ricemath_unitsglue.h, docs/worker-notes/demand-b7e44e22cee24ff29bf4c678ff0817f3.md, tools/gate.sh, tools/gen_capi.py.
