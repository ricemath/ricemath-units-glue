# Changelog

## Unreleased

- `python/`: unpublished ctypes package, equal-bit fixture replay, thread tests and a checked [Python example and guide](docs/python.md).
- `wasm/`: unpublished WebAssembly module, private JavaScript wrapper, fixture replay and a checked [Node example and guide](docs/wasm.md).
- `capi/`: unpublished C library with 37 exports, caller-owned error details, tests and a checked [C99 example and guide](docs/c-api.md).

## 0.1.0 (not yet published)

- Exact unit algebra: `product`, `quotient`, `power`, `root`, `factor_value`, `conversion`.
- Symbol and prefix lookup: `find_unit`, `find_prefix`.
- Scalar and exact rational conversion: `convert`, `convert_exact`.
- Reusable and all-or-nothing slice conversion: `converter`, `convert_slice`.
- SI base formatting and table symbols: `format_base`, `symbol_of`.
- Generated argument-unit checks: `arguments`, `find_argument`, `check_argument`.
- Unit-text parsing and conversion: `parse_unit`, `convert_text`.
- Shared exact `Rational`, checked `Dimension`, sealed `Float`, unit and error types;
  `no_std` support, no allocation, and `libm` as the only dependency.
- Generated tables: 58 units, 25 prefixes, powers of pi and 314 psychro argument rows.
- [Validation report](docs/validation-report.json): 3,662 fixture replays over exact, f64 and f32
  routes, including expected errors and independent route X comparisons; route P Rust property tests.
- Release function and accuracy tables, examples and an owner checklist. Publishing remains disabled.
