Plan: write tools/gen_capi.py (reads capi/src/lib.rs, writes the C99 header), generate the header, add four gate steps before GATE GREEN.
Read lib.rs, gate.sh and ruff.toml first. Consts, structs and fixed functions are parsed from the macro lines of lib.rs.
- Done: generator, header (142 lines), gate steps; ruff with ALL rules is clean.
- Tries: a changed parameter name fails --check; an unknown kind `bogus` fails and names rm_unitsglue_root; both put back.
- Running tools/gate.sh now (also covers the symbol step and the C99/C++11 step).
