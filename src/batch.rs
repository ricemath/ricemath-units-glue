//! A conversion object for many values, and the conversion of a slice in place.
//!
//! Status: planned. Row `BATCH-CONVERT` writes this module and its test file `tests/batch.rs`,
//! and sets `status: implemented` in `spec/batch.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep the signatures exactly; the spec file holds the rules, the citations
//! and the routes):
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct Converter<T> { ratio: T, zero: T }      // fields private
//! impl<T: Float> Converter<T> {
//!     pub fn ratio(&self) -> T
//!     pub fn zero(&self) -> T
//!     pub fn apply(&self, value: T) -> Result<T, Error>
//! }
//! pub fn converter<T: Float>(from: &Unit, to: &Unit) -> Result<Converter<T>, Error>
//! pub fn convert_slice<T: Float>(values: &mut [T], from: &Unit, to: &Unit) -> Result<(), Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/batch.yaml` | `converter`, `convert_slice` | `values.tsv converter`, `convert_slice` (and `values_f32.tsv`) |
//!
//! The method is the method of `convert` (`src/convert.rs`, design point G6 of `PLAN.md`),
//! split in two steps, so that each result has the same bits as `convert`:
//!
//! ```text
//! converter: steps 2 to 4 of convert: c = crate::algebra::conversion(from, to)?;
//!   ratio = c.ratio().to_float::<T>() (None: NoValue), times T::pi_power(c.pi()) when
//!   c.pi() != 0 (None: NoValue; the product finite and >= T::MIN_POSITIVE, else NoValue);
//!   zero = c.zero().to_float::<T>() (None: NoValue).
//! apply: value not finite: InvalidInput "value"; y = (value - zero) * ratio; y not finite:
//!   NoValue.
//! convert_slice: (1) every value finite, else InvalidInput "values" and no value changes;
//!   (2) the converter (its errors); (3) apply to every value without a write: when a result
//!   is not finite, NoValue and no value changes; (4) write the results.
//! ```
//!
//! Do not call `crate::convert` (another row writes it); write the four steps here.
