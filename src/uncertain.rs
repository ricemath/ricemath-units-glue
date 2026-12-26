//! The conversion of a value together with its standard deviation.
//!
//! [`Measured`] holds a value and a standard deviation (`std_dev`). The standard deviation is
//! in the unit of its number. [`convert_u`], [`convert_text_u`] and [`Converter::apply_u`]
//! convert both numbers. The value has the bits of the plain call. The standard deviation is
//! multiplied by the absolute value of the rounded ratio. The offset of a temperature unit is
//! never added to it, because a standard deviation is a difference. A standard deviation of
//! 0 means an exact value.

use crate::batch::{Converter, converter};
use crate::error::{Error, invalid};
use crate::float::Float;
use crate::parse::parse_unit;
use crate::unit::Unit;

/// A value with its standard deviation.
///
/// The fields are private. Build it with [`Measured::new`] or [`Measured::exact`].
///
/// # Errors
///
/// [`Measured::new`] rejects a standard deviation that is negative, infinite or NaN.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// A value with a checked standard deviation.
    /// # Usage
    ///
    /// The standard deviation must be finite and not negative. Negative zero is accepted and
    /// stored as zero. The value is checked when it is converted.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`std_dev`) for a negative number, infinity or NaN.
    /// # Examples
    ///
    ///     use ricemath_units_glue::uncertain::Measured; assert_eq!(Measured::new(1.0_f64, 0.5).unwrap().std_dev(), 0.5);
    /// # How it fits
    /// Pass the result to [`convert_u`]. Use [`Measured::exact`] when there is no uncertainty.
    ///
    /// # See also
    /// [`Measured::exact`].
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measurednew`.
    pub fn new(value: T, std_dev: T) -> Result<Self, Error> {
        if !std_dev.is_finite() {
            return Err(invalid("std_dev", "must be finite"));
        }
        if std_dev < T::ZERO {
            return Err(invalid("std_dev", "must not be negative"));
        }
        Ok(Self {
            value,
            std_dev: std_dev.abs(),
        })
    }

    /// An exact value: the standard deviation is 0.
    /// # Usage
    ///
    /// Use it for a value with no uncertainty.
    /// # Examples
    ///
    ///     use ricemath_units_glue::uncertain::Measured; assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// # How it fits
    /// It is the same as [`Measured::new`] with a standard deviation of 0, and it cannot fail.
    ///
    /// # See also
    /// [`Measured::new`].
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measuredvalue`.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The value.
    /// # Usage
    ///
    /// Read the value that was stored.
    /// # Examples
    ///
    ///     use ricemath_units_glue::uncertain::Measured; assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    /// # How it fits
    /// Read the result of [`convert_u`] with this call.
    ///
    /// # See also
    /// [`Measured::std_dev`].
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measuredvalue`.
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation, in the unit of the value.
    /// # Usage
    ///
    /// Read the standard deviation that was stored.
    /// # Examples
    ///
    ///     use ricemath_units_glue::uncertain::Measured; assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// # How it fits
    /// Read the result of [`convert_u`] with this call.
    ///
    /// # See also
    /// [`Measured::value`].
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measuredvalue`.
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

impl<T: Float> Converter<T> {
    /// Convert a value and its standard deviation with the stored coefficients.
    /// # Usage
    ///
    /// The value is `(value - zero) * ratio`, the bits of [`Converter::apply`]. The standard
    /// deviation is `std_dev * |ratio|`. The zero point is not used for it.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`value`) for NaN or infinity; [`Error::NoValue`] if the value
    /// is not finite; [`Error::InvalidInput`] (`std_dev`) if the new standard deviation is not
    /// finite.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; use ricemath_units_glue::uncertain::Measured; let c = converter::<f64>(&Unit::ONE, &Unit::ONE).unwrap(); assert_eq!(c.apply_u(Measured::new(2.0, 0.5).unwrap()).unwrap().std_dev(), 0.5);
    /// # How it fits
    /// Build the converter with [`converter`]. [`convert_u`] does both steps for one value.
    ///
    /// # See also
    /// [`Converter::apply`].
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#converterapply_u`.
    /// - jcgm2008 (Joint Committee for Guides in Metrology, 2008): formula, locator missing; not read.
    /// - Gap: propagation of uncertainty (JCGM 100:2008) was not read.
    pub fn apply_u(&self, value: Measured<T>) -> Result<Measured<T>, Error> {
        let y = self.apply(value.value)?;
        let s = value.std_dev * self.ratio().abs();
        if !s.is_finite() {
            return Err(invalid("std_dev", "the converted value is too large"));
        }
        Ok(Measured {
            value: y,
            std_dev: s,
        })
    }
}

/// Convert a value with its standard deviation between units of the same dimension.
/// # Usage
///
/// The value has the bits of [`crate::convert()`]. The standard deviation is multiplied by the
/// absolute value of the same rounded ratio. The offset is never added to it.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`value`) for NaN or infinity, checked first;
/// [`Error::DimensionMismatch`] for different dimensions; the other errors of
/// [`crate::convert()`]; [`Error::InvalidInput`] (`std_dev`) if the new standard deviation
/// is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::uncertain::{Measured, convert_u};
/// use ricemath_units_glue::UNITS;
/// let unit = |s: &str| UNITS.iter().find(|d| d.symbol == s).map(|d| d.unit).unwrap();
/// let m = Measured::new(32.0_f64, 1.8).unwrap();
/// let r = convert_u(m, &unit("degF"), &unit("degC")).unwrap();
/// assert_eq!(r.value().to_bits(), 0.0_f64.to_bits());
/// assert!((r.std_dev() - 1.0).abs() < 1e-12);
/// ```
/// # How it fits
/// For unit text use [`convert_text_u`]. For many values build a [`Converter`] and call [`Converter::apply_u`].
///
/// # See also
/// [`convert_text_u`].
/// # References
///
/// - Same method as `Converter::apply_u`.
/// - Gap: propagation of uncertainty (JCGM 100:2008) was not read.
pub fn convert_u<T: Float>(
    value: Measured<T>,
    from: &Unit,
    to: &Unit,
) -> Result<Measured<T>, Error> {
    if !value.value.is_finite() {
        return Err(invalid("value", "must be finite"));
    }
    converter::<T>(from, to)?.apply_u(value)
}

/// Convert a value with its standard deviation between two unit expressions.
/// # Usage
///
/// Parse `from`, then `to`, then call [`convert_u`].
///
/// # Errors
///
/// [`Error::InvalidInput`] (`value`) for NaN or infinity, checked first; the errors of
/// [`crate::parse_unit`] for `from`, then for `to`; the errors of [`convert_u`].
/// # Examples
///
///     use ricemath_units_glue::uncertain::*; assert_eq!(convert_text_u(Measured::new(1.0_f64, 0.5).unwrap(), "km", "m").unwrap().std_dev(), 500.0);
/// # How it fits
/// It is [`convert_u`] with unit text, like [`crate::convert_text`] for a plain value.
///
/// # See also
/// [`convert_u`].
/// # References
///
/// - Same method as `convert_u`.
/// - Gap: propagation of uncertainty (JCGM 100:2008) was not read.
pub fn convert_text_u<T: Float>(
    value: Measured<T>,
    from: &str,
    to: &str,
) -> Result<Measured<T>, Error> {
    if !value.value.is_finite() {
        return Err(invalid("value", "must be finite"));
    }
    let f = parse_unit(from)?;
    let t = parse_unit(to)?;
    convert_u(value, &f, &t)
}
