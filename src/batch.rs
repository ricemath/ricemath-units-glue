//! A conversion object for many values, and the conversion of a slice in place.
//!
//! Status: implemented. Row `BATCH-CONVERT` writes this module and its test file `tests/batch.rs`,
//! and sets `status: implemented` in `spec/batch.yaml`.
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
//!   ratio = T::from_fraction(c.ratio()) (None: NoValue), times T::pi_power(c.pi()) when
//!   c.pi() != 0 (None: NoValue; the product finite and >= T::MIN_POSITIVE, else NoValue);
//!   zero = T::from_fraction(c.zero()) (None: NoValue).
//! apply: value not finite: InvalidInput "value"; y = (value - zero) * ratio; y not finite:
//!   NoValue.
//! convert_slice: (1) every value finite, else InvalidInput "values" and no value changes;
//!   (2) the converter (its errors); (3) apply to every value without a write: when a result
//!   is not finite, NoValue and no value changes; (4) write the results.
//! ```
//!
//! Do not call `crate::convert` (another row writes it); write the four steps here.

use crate::algebra::conversion;
use crate::error::{Error, invalid, not_finite};
use crate::float::Float;
use crate::unit::Unit;

/// A conversion with its ratio and zero point rounded once to `T`.
///
/// Construct with [`converter`]. Each application computes `(value - zero) * ratio`
/// in that order, with the same bits as the scalar conversion method.
///
/// # Errors
///
/// Construction checks the units and coefficient range; [`Self::apply`] rejects
/// nonfinite inputs and results.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::{Converter, Unit, converter};
/// let map: Converter<f32> = converter(&Unit::ONE, &Unit::ONE)?;
/// assert_eq!(map.apply(2.0)?, 2.0);
/// # Ok::<(), ricemath_units_glue::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Converter<T> {
    ratio: T,
    zero: T,
}

impl<T: Float> Converter<T> {
    /// The rounded ratio, including the rounded power of pi when present.
    /// # Usage
    /// Reuse a prepared conversion for repeated values or coefficient inspection.
    ///
    /// # Errors
    ///
    /// None: returns the coefficient checked at construction.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; assert_eq!(converter::<f64>(&Unit::ONE, &Unit::ONE).unwrap().ratio(), 1.0);
    /// # How it fits
    /// Get the converter from [`converter`]. [`Self::zero`] and [`Self::apply`] use the same stored numbers.
    ///
    /// # See also
    /// [`converter`].
    /// # References
    ///
    /// - Method: `docs/methods/batch.md#converterratio`.
    #[must_use]
    pub fn ratio(&self) -> T {
        self.ratio
    }

    /// The zero point rounded to `T`; applying this value gives exactly zero.
    /// # Usage
    /// Reuse a prepared conversion for repeated values or coefficient inspection.
    ///
    /// # Errors
    ///
    /// None: returns the coefficient checked at construction.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; assert_eq!(converter::<f64>(&Unit::ONE, &Unit::ONE).unwrap().zero(), 0.0);
    /// # How it fits
    /// Get the converter from [`converter`]. [`Self::ratio`] gives the factor. [`Self::apply`] subtracts this number first.
    ///
    /// # See also
    /// [`converter`].
    /// # References
    ///
    /// - Method: `docs/methods/batch.md#converterratio`.
    #[must_use]
    pub fn zero(&self) -> T {
        self.zero
    }

    /// Convert a finite value with `(value - zero) * ratio`, in that order.
    /// # Usage
    /// Reuse a prepared conversion for repeated values or coefficient inspection.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`value`) for NaN or infinity; [`Error::NoValue`]
    /// if the result is not finite.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; assert_eq!(converter::<f64>(&Unit::ONE, &Unit::ONE).unwrap().apply(2.0).unwrap(), 2.0);
    /// # How it fits
    /// Build the converter once with [`converter`], then call this for each value. [`convert_slice`] loops over a list for you.
    ///
    /// # See also
    /// [`converter`].
    /// # References
    ///
    /// - Method: `docs/methods/batch.md#converterapply`.
    pub fn apply(&self, value: T) -> Result<T, Error> {
        if !value.is_finite() {
            return Err(invalid("value", "must be finite"));
        }
        let result = (value - self.zero) * self.ratio;
        if !result.is_finite() {
            return Err(not_finite());
        }
        Ok(result)
    }
}

/// Prepare a conversion by rounding the exact ratio and zero point once to `T`.
/// # Usage
///
/// When the ratio has a power of pi, multiply its rounded rational part by the
/// rounded table value and require a finite normal product. Units must have the
/// same dimension. Coefficients follow the scalar conversion method.
///
/// # Errors
///
/// [`Error::DimensionMismatch`] for incompatible units; [`Error::NoValue`] if
/// exact conversion arithmetic overflows, a coefficient cannot be represented,
/// or the power of pi is unavailable or gives a nonfinite or subnormal ratio.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::Unit;
/// let c = ricemath_units_glue::batch::converter::<f64>(&Unit::ONE, &Unit::ONE)?;
/// assert_eq!(c.apply(2.0)?.to_bits(), 2.0_f64.to_bits());
/// # Ok::<(), ricemath_units_glue::Error>(())
/// ```
/// # How it fits
/// Use it when [`crate::convert()`] would repeat the same work. [`convert_slice`] does the loop on a list. The method is [conversion of units](https://en.wikipedia.org/wiki/Conversion_of_units), rounded once to `T`.
///
/// # See also
/// [`convert_slice`].
/// # References
///
/// - Method: `docs/methods/batch.md#converter`.
/// - thompson2008 (Thompson, A., 2008): constants, locator Sec. 4.2.1.1 (T0 = 273.15 K, printed pp. 5-6); Appendix B.8, printed p. 48 (degree Celsius, degree Fahrenheit, degree Rankine entries); read directly.
pub fn converter<T: Float>(from: &Unit, to: &Unit) -> Result<Converter<T>, Error> {
    let c = conversion(from, to)?;
    let mut ratio = T::from_fraction(c.ratio()).ok_or_else(not_finite)?;
    if c.pi() != 0 {
        ratio = ratio * T::pi_power(c.pi()).ok_or_else(not_finite)?;
        if !ratio.is_finite() || ratio < T::MIN_POSITIVE {
            return Err(not_finite());
        }
    }
    let zero = T::from_fraction(c.zero()).ok_or_else(not_finite)?;
    Ok(Converter { ratio, zero })
}

/// Convert a slice in place, leaving every input unchanged on any error.
/// # Usage
///
/// First check every input is finite, then construct the converter and check
/// every result without a write. Only then write `(value - zero) * ratio` for
/// every element. This uses three iterator passes and no allocation. An empty
/// slice still checks the conversion of the units.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`values`) if any input is NaN or infinite, before
/// checking units. Otherwise errors from [`converter`] or [`Error::NoValue`]
/// if any result is not finite. No error changes any element.
/// # Examples
/// ```
/// # use ricemath_units_glue::*;
/// let mut v = [2.0_f64]; convert_slice(&mut v, &Unit::ONE, &Unit::ONE)?; assert_eq!(v, [2.0]);
/// # Ok::<(), Error>(())
/// ```
/// # How it fits
/// It builds a [`converter`] inside. Use [`crate::convert()`] for one value. The list changes in place, so keep a copy if you need the old numbers.
///
/// # See also
/// [`converter`].
/// # References
///
/// - Same method as `converter`.
pub fn convert_slice<T: Float>(values: &mut [T], from: &Unit, to: &Unit) -> Result<(), Error> {
    if values.iter().any(|value| !value.is_finite()) {
        return Err(invalid("values", "must all be finite"));
    }
    let c = converter::<T>(from, to)?;
    for &value in values.iter() {
        c.apply(value)?;
    }
    for value in values.iter_mut() {
        *value = (*value - c.zero) * c.ratio;
    }
    Ok(())
}
