//! The conversion of a value from one unit to another.
//!
//! Status: planned. Row `SCALAR-CONVERT` writes this module and its test file
//! `tests/convert.rs`, and sets `status: implemented` in `spec/convert.yaml`. Nothing else is
//! in this file yet.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the rules, the
//! citations and the routes):
//!
//! ```text
//! pub fn convert<T: Float>(value: T, from: &Unit, to: &Unit) -> Result<T, Error>
//! pub fn convert_exact(value: Rational, from: &Unit, to: &Unit) -> Result<Rational, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/convert.yaml` | `convert`, `convert_exact` | `values.tsv convert` (and `values_f32.tsv`), `exact.tsv convert_exact` |
//!
//! `convert`, the method (design point G6 of `PLAN.md`), in this order:
//!
//! ```text
//! 1. value not finite: Error::InvalidInput { name: "value", .. }.
//! 2. c = crate::algebra::conversion(from, to)?  (DimensionMismatch, NoValue)
//! 3. r = c.ratio().to_float::<T>(); None: NoValue. When c.pi() != 0: r = r * T::pi_power(c.pi())
//!    (None: NoValue), and r must be finite and >= T::MIN_POSITIVE (else NoValue).
//! 4. z = c.zero().to_float::<T>(); None: NoValue (0 gives 0).
//! 5. y = (value - z) * r: two IEEE operations, in this order. y not finite: NoValue.
//! ```
//!
//! The stable form `(value - z) * r` gives exactly 0 at the zero point (`32 degF` is `0 degC`,
//! `273.15 K` is `0 degC` when `273.15` is the value of `T` nearest to the zero point of the
//! row). The form `value * r + c` does not. The bound of the fixtures is the condition bound
//! `k * (eps * |r| * (|value| + |zero|) + tiny)`, `k = 4` (`k = 8` when `pi != 0`).
//!
//! `convert_exact`: `(value - zero) * ratio` in `Rational` (exact). Errors in this order:
//! `DimensionMismatch` and `NoValue` of `conversion`; `NoValue` when `c.pi() != 0` (the result
//! is not rational) or a step leaves `i128`.
