# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | float oracle (60 digits) and route S of each rounding (`libmp.from_rational`) |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float32 and float64 mirror of the stated method |
| scipy | 1.18.1 | BSD-3-Clause | documentation | `scipy.constants` called for route X values; source not read |
| PyYAML | 6.0.3 | MIT | documentation | reads the spec files of other ricemath crates (signature generator) |
| Python standard library | 3.14.4 | PSF | documentation | `fractions.Fraction` for the exact oracle; the generators and the gate checks |
| ricemath-psychro, ricemath-fluid-friction, ricemath-ht-hx spec files | commits in `src/generated/signatures.rs` | MIT OR Apache-2.0 (same holder) | yes | the stated argument names and units (read only) |
| SI Brochure (BIPM); NIST SP 811 | - | - | not read | the exact definitions as commonly known (`read: none`) |
| pint, astropy.units, sympy.physics.units, uom | - | BSD-3-Clause, BSD-3-Clause, BSD-3-Clause, MIT OR Apache-2.0 | not read | units libraries: not read, not run, not ported |
<!-- parts -->

Values: mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 (Python 3.14.4, the oracle environment of the owner);
PyYAML 6.0.3 (system Python 3.14.4). The generators call these packages for values. Their source code was
not read.

The Rust code is written new from the definitions, the grammar and the methods of the specs: exact
rational arithmetic, correct rounding by integer division, recursive descent. No upstream code is ported.

Statement: the authors did not read, translate or run the source or tests of any units library while
writing this repository. Nothing was downloaded.

## Citations

These citations give the definitions and their provenance.
`read: none` means that the source text was not read.

| Source | Recorded read state | Recorded locator | Read |
|---|---|---|---|
| SI Brochure (BIPM): SI base and derived units, symbols and prefixes | `none` | `missing` | none |
| NIST Special Publication 811 (2008): temperature zero points and factors (Sec. 4.2.1.1, Appendix B.8 p. 48); read from https://nvlpubs.nist.gov/nistpubs/Legacy/SP/nistspecialpublication811e2008.pdf, 2026-12-26, SHA-256 788dd8f0bcb0ec06e40c300690266742532a7e760a93be57764b77ed0ef3482f | `direct` | see `docs/bibliography/functions.toml` | direct |
| Engineering unit-text conventions: the stated `* / ^` grammar | `none` | `missing` | none |
| Spec files of ricemath-psychro, ricemath-fluid-friction and ricemath-ht-hx | `direct` (signature generator) | `spec/**/*.yaml` of each crate; commits in `src/generated/signatures.rs` | direct |

The specs in `spec/` give the citations for each function.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
| https://nvlpubs.nist.gov/nistpubs/Legacy/SP/nistspecialpublication811e2008.pdf | 2026-12-26 | 788dd8f0bcb0ec06e40c300690266742532a7e760a93be57764b77ed0ef3482f | not kept: docs/sources/nist-sp-811-2008.pdf |
