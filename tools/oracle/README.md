# tools/oracle and tools/glue

Python tools that make the generated tables and the fixtures. They need mpmath, numpy and scipy (the
oracle environment of the owner) and PyYAML (the signature generator). The gate does not run them; it
checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only oracle text: the unit table with the stated definitions (route O) and a second chain of units for each row (route S); the prefixes; the algebra; the lookup rule; the parser of unit text; the conversion map; correct rounding to f32 and f64. Python `Fraction` only. |
| `rustgen.py` | Rust literals: rationals, float bit patterns, unit constants, the tables of `pi^k`. |
| `gen_fixtures.py` | Writes `src/generated/units.rs`, `values.tsv`, `values_f32.tsv`, `exact.tsv` and `MANIFEST`. Route X is `scipy.constants`; the float mirror (numpy) checks each bound. It stops when route O and route S differ. |
| `../glue/gen_signatures.py` | Reads the spec files of other ricemath crates (only the stated names and units) and writes `tools/glue/signatures.tsv` and `src/generated/signatures.rs`. |

Run from the repository root (about 2 seconds):

```
nice -n 10 python3 -I tools/glue/gen_signatures.py --source <psychro> --source <fluidfriction> --source <hx>
nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of a generator source changes its sha256 in `MANIFEST`, so the gate fails until the generators
are run again. Function rows do not run them and do not edit `tools/` or `src/generated/`.
