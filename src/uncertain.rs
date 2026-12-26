//! The conversion of a value together with its standard deviation.
//!
//! [`Measured`] holds a value and a standard deviation (`std_dev`). The standard deviation is
//! in the unit of its number. [`convert_u`], [`convert_text_u`] and [`Converter::apply_u`]
//! convert both numbers. The value has the bits of the plain call. The standard deviation is
//! multiplied by the absolute value of the rounded ratio. The offset of a temperature unit is
//! never added to it, because a standard deviation is a difference. A standard deviation of
//! 0 means an exact value.
//!
//! The types are shared by the ricemath libraries: they are re-exported from
//! `ricemath_core::measured`.

use crate::batch::{Converter, converter};
use crate::error::{Error, invalid};
use crate::float::Float;
use crate::parse::parse_unit;
use crate::unit::Unit;

pub use num_core::Fraction;
pub use num_core::measured::{
    Measured, MeasuredFloat, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
};

impl From<UncertainError> for Error {
    /// The error of this library for a shared uncertain-number error.
    ///
    /// A bad standard deviation gives [`Error::InvalidInput`] (`std_dev`), the same as
    /// [`Measured::new`] gave before the type was shared.
    fn from(e: UncertainError) -> Self {
        match e {
            UncertainError::BadStdDev { input } => invalid(
                if input.is_empty() { "std_dev" } else { input },
                "must not be negative",
            ),
            UncertainError::BadCorrelation { reason } => invalid("correlation", reason),
            UncertainError::Unavailable(u) => Error::NoValue { reason: u.reason },
            _ => invalid("std_dev", "is not valid"),
        }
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
        let y = self.apply(value.value())?;
        let s = value.std_dev() * self.ratio().abs();
        if !s.is_finite() {
            return Err(invalid("std_dev", "the converted value is too large"));
        }
        Measured::new(y, s.abs()).map_err(Error::from)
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
    if !value.value().is_finite() {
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
    if !value.value().is_finite() {
        return Err(invalid("value", "must be finite"));
    }
    let f = parse_unit(from)?;
    let t = parse_unit(to)?;
    convert_u(value, &f, &t)
}
