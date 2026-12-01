//! The SI base form of a dimension as text, and the table symbol of a unit.
//!
//! Status: planned. Row `BASE-FORMAT` writes this module and its test file `tests/format.rs`,
//! and sets `status: implemented` in `spec/format.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the rules, the
//! citations and the routes):
//!
//! ```text
//! pub fn format_base(d: Dimension, buf: &mut [u8]) -> Result<&str, Error>
//! pub fn symbol_of(u: &Unit) -> Result<&'static str, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/format.yaml` | `format_base`, `symbol_of` | `exact.tsv format_base`, `symbol_of` |
//!
//! `format_base`: the symbols of `crate::dimension::BASE_UNITS` (`kg m s A K mol cd`) in this
//! order, only those with an exponent other than 0, joined by `*`. Exponent 1: the symbol
//! alone; any other exponent: the symbol, `^` and the decimal exponent with `-` for a negative
//! value and no `+` (for example `kg*m^-1*s^-2`, `m^-2147483648`). The dimensionless dimension
//! is `1`. The text is written to the start of `buf` and returned as `&str` (no allocation:
//! use `core::str::from_utf8` on the written part and map its error to `Error::NoValue`).
//! Input rule: the text fits in `buf` (`InvalidInput` with the name `buf`, "is too short for
//! the text"). The parser of the crate reads the text back: `parse_unit(format_base(d))` is
//! the coherent SI unit of `d` (factor 1).
//!
//! `symbol_of`: the symbol of the first row of `crate::UNITS` (in table order) whose unit is
//! equal to `u` (`==`: dimension, factor, power of pi, offset and value); else
//! `Error::InvalidInput { name: "u", reason: "no unit of the table is equal" }`. The first row
//! wins, so `L` (not `l`), `BTU_IT` (not `Btu`) and `lb` (not `lbm`) are returned.
