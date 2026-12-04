# PLAN: ricemath-units-glue

Status: all rows of release 0.1 are done. The owner decides and then publishes.
Nothing is published; the crate has `publish = false`.

Plan row: MEAS-2 (`ricemathplan/domains/meas-uncertainty-units.md`): "Generated `uom` wrappers from
function specs; Python pint adapters"; source "own"; size S; note "Generated, not hand-written". The shelf
file says of `uom`: "use, do not build".

## Why the crate is worth it, and what 0.1 is (the plan row cannot be built today)

1. `uom` is in no box cache and `pint` is not installed, and a ricemath crate may not depend on another
   ricemath crate (offline gate). So 0.1 is the part that needs neither: exact unit data, a parser and checked
   conversion. It is NOT a typed quantity system (that is `uom`: use, do not build).
2. Every factor is an exact `i128` rational from its stated definition, checked by a second chain of units
   and by `scipy.constants`; the conversions have a stated bound and give exact 0 at a zero point.
3. `no_std`, no allocation, `f32` and `f64`: unit text at the edge of WASM calculators, embedded tools and
   bindings (psychro has SI and IP variants; its spec units are in the table today).
4. The spec-signature table is generated from the spec files of other crates, so a caller can check and
   convert its inputs for those functions without a dependency on them.
5. Clean provenance: written from the definitions; no units library read or ported.

## Scope of release 0.1 (decisions the owner can change)

| Module | Functions | Row |
|---|---|---|
| `dimension` | type `Dimension` (7 SI base exponents, `i32`); `const fn` `mul`, `div`, `powi`, `pow_ratio` | seed |
| `rational` | type `Rational` (`i128`, reduced, checked; `to_float` with one rounding) | seed |
| `unit`, `table` | types `Unit`, `Conversion`, `UnitDef`, `Kind`, `Prefix`, `Argument`, `Role` | seed |
| `generated` | `UNITS` (58 rows), `PREFIXES` (25 rows), `PI_POWERS_F64/F32`, `ARGUMENTS` (314 rows) | seed (generated) |
| `algebra` | `product`, `quotient`, `power`, `root`, `factor_value`, `conversion` | seed |
| `lookup` | `find_unit`, `find_prefix` | UNIT-LOOKUP |
| `convert` | `convert`, `convert_exact` | SCALAR-CONVERT |
| `batch` | type `Converter`; `converter`, `convert_slice` | BATCH-CONVERT |
| `format` | `format_base`, `symbol_of` | BASE-FORMAT |
| `signature` | `arguments`, `find_argument`, `check_argument` | SIGNATURE-CHECK |
| `parse` | `parse_unit`, `convert_text` | UNIT-PARSER |

Decisions (each one is open to the owner):

- D-U1. The `uom` feature (generated `uom` wrappers) waits for one owner-approved fetch of `uom` into the
  box caches. The Python pint adapter waits for `pint` in the oracle environment. Both are later rows.
- D-U2. The shelf facade `ricemath-meas` re-exports this crate; this crate does not re-export others.
- D-U3. `Btu` is an alias of `BTU_IT` (the IT Btu); `cal_IT` only, no thermochemical calorie; `lb` and
  `lbm` are the pound (mass); `gal` is the US liquid gallon; `hp` is the mechanical horsepower (550 ft lbf/s).
- D-U4. `mmHg` is the conventional value `13595.1 kg/m^3 * g_n * 1 mm = 133.322387415 Pa`; `torr` is
  `101325/760 Pa`. They differ by 1.4e-7. (`scipy.constants.mmHg` is the torr: no route X for `mmHg`.)
- D-U5. The degree of angle is `(1/180) pi rad`: a factor is a rational number times `pi^k`, `|k| <= 4`
  for a unit, `|k| <= 8` for a ratio of two units (tables of `pi^k` rounded to nearest).
- D-U6. Affine rule: `degC` and `degF` are absolute scales with an offset. The parser accepts one only as
  the whole text; in a compound expression it is `AffineInCompound` (use `delta_degC`, `delta_degF`). The
  algebra refuses an affine operand. `K` and `degR` are linear.
- D-U7. Limits: exact factors and offsets fit in `i128` (else `NoValue`: for example `Qm^2`, `g^13`);
  exponents in `i32`; a text exponent has at most 99 in magnitude; at most 8 open parentheses.
- D-U8. The spec-signature table holds only what the specs state. `ricemath-psychro` states units (314
  rows, variants `si` and `ip`). `ricemath-fluid-friction` (38 specs) and `ricemath-ht-hx` (9 specs) state no
  units: 0 rows. Gap: those crates take SI by their docs, not by their specs; a spec field `unit` per
  argument in those crates would fill the table on the next generator run.
- D-U9. The brief asked for 6 to 9 parallel rows. This size-S crate has 5 parallel rows and 1 dependent
  row (the parser needs the lookup, the conversion and the base form); more rows would grow the scope.

## Design points

- G1. Float: the sealed trait `Float` (`src/float.rs`) for `f32` and `f64`; `ldexp` through `libm`; `pi^k`
  from the generated tables. Results are the same bits on every platform.
- G2. `Dimension { exponents: [i32; 7] }` in the order `kg, m, s, A, K, mol, cd`. Every operation is a
  checked `const fn` (`NoValue` when an exponent leaves `i32`). `pow_ratio(p, q)`: integral results only.
- G3. Errors: one `#[non_exhaustive]` enum: `InvalidInput { name, reason }`, `Syntax { position, reason }`,
  `UnknownUnit { position }`, `PrefixNotAllowed { position }`, `AffineInCompound { position }`,
  `DimensionMismatch { from, to }`, `NoValue { reason }`. Positions are byte offsets. `#![forbid(unsafe_code)]`;
  `no_std` without the default feature `std`; no allocation.
- G4. `Unit`: SI value `= (v + offset) * factor * pi^pi`; `factor` a positive `Rational`; `offset` 0
  except for `degC` (273.15) and `degF` (459.67, factor 5/9); `value` the factor as `f64` by the method of
  `factor_value` (rational rounded to nearest, times `pi^pi` rounded, rounded).
- G5. Lookup rule: exact symbol first; then the prefix `da`, then the prefixes of one character (`µ` and
  `u` are micro); a unit that takes no prefix gives `PrefixNotAllowed`; else `UnknownUnit`. `kg` takes no
  prefix; the prefixes of mass go on `g`.
- G6. Conversion: `c = conversion(from, to)` (exact ratio, pi power, zero point); float method
  `y = (value - T(zero)) * T(ratio * pi^pi)`. Bound: `k (eps |ratio pi^pi| (|value| + |zero|) + tiny)`,
  `k = 4` (8 when pi != 0). The stable form gives exact 0 at the zero point.
- G7. Grammar of unit text: `*` and `/` left to right, `^` and a signed int (at most 99), parentheses (at
  most 8 open), `1`, symbols of ASCII letters, `_` and `µ`, spaces around tokens. The full grammar and the
  error positions are in `src/parse.rs`.
- G8. Exact results are compared as text: units (`dims;num/den;pi;onum/oden`), conversions
  (`num/den;pi;znum/zden`), table rows.

## Fixture layout

Float files (`values.tsv` f64, `values_f32.tsv` f32): columns `function, value, units, error, o, scale, k,
x`. `value` is the input value (exact in the type) or `-` (`factor_value`); `units` is `spec` or
`specFrom,specTo` (`convert`, `converter`, `convert_slice`) or `textFrom,textTo` (`convert_text`).

`exact.tsv`: columns `function, args, error, value, x`.

A spec is `1`, one table symbol (an affine unit too), or items `[prefix|]symbol[^int]` joined by one space,
multiplied by `algebra::product` and `algebra::power` (`BTU_IT h^-1 ft^-2 delta_degF^-1`, `k|m`). The decoder
is `tests/common/mod.rs` (`unit_of`).

| Function | args | value |
|---|---|---|
| `product`, `quotient`, `conversion` | `specA,specB` | unit text / `num/den;pi;znum/zden` |
| `power`, `root` | `spec,k` | unit text |
| `find_unit`, `find_prefix` | the symbol itself | unit text / `symbol|name|exponent` |
| `parse_unit` | the text itself | unit text |
| `format_base` | 7 exponents, then `buf.len()` | the text |
| `symbol_of` | spec | the symbol |
| `arguments` | `krate,function,variant` | `count|name:role,...` |
| `find_argument` | `krate,function,variant,name` | `role|stated|expression|unit text` |
| `check_argument` | `krate,function,variant,name,spec` | conversion text |
| `convert_exact` | `num/den,specA,specB` | `num/den` |

Unit text: `d0,...,d6;num/den;pi;onum/oden`. Error codes: `NoValue`, `InvalidInput:<name>`,
`Syntax@<byte>`, `UnknownUnit@<byte>`, `PrefixNotAllowed@<byte>`, `AffineInCompound@<byte>`,
`DimensionMismatch`.

## Sources and validation routes

- Route O: the stated definitions in Python `Fraction` (`tools/oracle/formulas.py`): inch = 0.0254 m,
  lb = 0.45359237 kg, g_n = 9.80665 m/s^2, BTU_IT = 1055.05585262 J, cal_IT = 4.1868 J, atm = 101325 Pa,
  and the others. Float results: mpmath at 60 digits.
- Route S: each table unit from a second chain of units (psi from lbf and ft; BTU_IT from cal_IT, the
  pound and 5/9 K; hp from the NIST decimal 745.69987158227022 W; the degree from one turn of 2 pi rad);
  each rounding by `mpmath.libmp.from_rational` at the precision of the type. The generator stops on any
  difference.
- Route X: `scipy.constants` 1.18.1 (BSD-3-Clause): the factors, a unit text evaluated by Python with those
  factors, and `convert_temperature`. Exact rows: factor within 8 eps of x; float rows: `|y - x| <= bound +
  |x - o|`. No x for `mmHg` (D-U4) and for the table order and text forms.
- Route P: the property tests of each test file (listed in each spec).
- Float mirror: numpy scalars of the stated method; the largest error is 0.755 (f64) and 1.299 (f32) units
  of `eps scale + tiny`, below `k / 2`. 100 (f64) and 97 (f32) rows have the exact result 0.
- Hard cases with rows: the zero points of the scales; `-459.67 degF`; overflow (`1.7e308 m` in `ft`);
  a ratio of `1e-38` (not normal in f32); `Qm` to `qm` (ratio beyond `i128`); `deg^5`; `g^13`; `psi^7`;
  roots that are not exact (`gal^(1/3)`); every syntax rule with its position; `mkg`, `kft`, `kdegC`;
  `µm` and `um`; aliases.

## Accuracy table

Largest route O errors from [the validation report](docs/validation-report.json), in units of
`eps * scale + tiny`; exact functions require text equality. These are measured fixture maxima,
not relative errors or bounds for every possible input.

| Function | f64 | f32 |
|---|---|---|
| `product` | exact | exact |
| `quotient` | exact | exact |
| `power` | exact | exact |
| `root` | exact | exact |
| `factor_value` | 8.015e-1 | 8.303e-1 |
| `conversion` | exact | exact |
| `find_unit` | exact | exact |
| `find_prefix` | exact | exact |
| `convert` | 9.630e-1 | 1.299e0 |
| `convert_exact` | exact | exact |
| `converter` | 9.630e-1 | 1.299e0 |
| `convert_slice` | 9.630e-1 | 1.299e0 |
| `format_base` | exact | exact |
| `symbol_of` | exact | exact |
| `parse_unit` | exact | exact |
| `convert_text` | 8.015e-1 | 8.701e-1 |
| `arguments` | exact | exact |
| `find_argument` | exact | exact |
| `check_argument` | exact | exact |

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, a generated table, the generators or `tests/common/`. If a row
cannot meet a tolerance or an exact value with a method that follows its module doc, the author does not
change the fixture and writes in the commit message: the function, the fixture rows (arguments), the
largest measured error in units of the fixture bound (exact rows: the expected and the actual text), and the
method used. The owner then decides on a new generator run.

## Rows

Key prefix `UNITSGLUE-`.

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, generated tables, `algebra`, oracle, fixtures, stubs, specs, gate | - |
| UNIT-LOOKUP | `lookup` | - |
| SCALAR-CONVERT | `convert` | - |
| BATCH-CONVERT | `batch` | - |
| BASE-FORMAT | `format` | - |
| SIGNATURE-CHECK | `signature` | - |
| UNIT-PARSER | `parse` | UNIT-LOOKUP, SCALAR-CONVERT, BASE-FORMAT |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` | report row |
| C-LIBRARY-1 to -6 | Unpublished C library (37 exports), generated header, error details, replay and thread tests, `docs/c-api.md` and checked C99 example | release 0.1 |
| PYTHON-1 to -4 | Unpublished ctypes package, public types and errors, equal-bit fixture replay, thread tests, `docs/python.md` and checked Python example | C-LIBRARY-1 to -6 |
| WASM-1 to -4 | Unpublished WebAssembly module (17 functions), private JavaScript wrapper, types check, fixture replay, `docs/wasm.md` and checked Node example | C-LIBRARY-1 to -6 |

The function rows edit disjoint files. Only the seed and the report row edit `src/lib.rs` and
`tools/gate.sh`; only the seed and the release row edit `Cargo.toml`, `README.md`, `CHANGELOG.md` and
`PLAN.md`.

## Later, not in 0.1

The `uom` feature and the pint adapter (D-U1); more units (yard, nautical mile, knot, short ton, kgf,
inH2O, ftH2O, the thermochemical calorie, the electronvolt, therm); unit text with decimal factors
(`1e3*m`); rational exponents of dimensions; a Python package, calculator pages, a C ABI and other
languages; the platform matrix; spec units of more crates (D-U8).

## Not measured or not done in the seed

- No book, brochure or paper was read: every citation of the crate is `read: none` with locator `missing`
  (the spec files of other ricemath crates are read by the signature generator: `read: direct`).
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests prove
  that the oracle values meet them and that broken values fail (`tests/fixtures.rs`).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step. Speed is not measured.
- Python lint: 34 (file, code) pairs are in `tools/lint/ruff-baseline.toml` (the generators); a later
  refactory row can shrink them.
