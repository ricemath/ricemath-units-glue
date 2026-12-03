Plan: write tools/gen_capi.py (reads capi/src/lib.rs, writes the C99 header), generate the header, add four gate steps before GATE GREEN.
Read lib.rs, gate.sh and ruff.toml first. Consts, structs and fixed functions are parsed from the macro lines of lib.rs.
- Next: write the generator, run it, then the three negative tries.
