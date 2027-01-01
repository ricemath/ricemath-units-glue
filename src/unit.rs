//! The unit type: a dimension, an exact factor (a rational number times an integer power of
//! pi), an exact offset, and the factor as `f64`.
//!
//! Design point G4 (`PLAN.md`). The value `v` of a quantity in a unit is the value
//! `(v + offset) * factor * pi^pi` in the coherent SI unit of its dimension. Only the absolute
//! temperature scales `degC` and `degF` have an offset: they are affine units. Every other unit
//! is linear (offset 0). Only the degree of angle (`deg`, `(1/180) pi`) has a power of pi.

use crate::dimension::Dimension;
use crate::error::{Error, invalid, not_finite};
use crate::float::{Float, MAX_PI_POWER};
use crate::rational::Fraction;

/// The largest `|pi|` of a unit (the power of pi in its factor); design point G4.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_units_glue::MAX_UNIT_PI, 4);
/// ```
pub const MAX_UNIT_PI: i32 = 4;

/// A unit of measurement: exact and immutable. Make one with the unit table
/// ([`crate::UNITS`]), the algebra ([`crate::algebra`]) or [`Unit::new`].
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::{Unit, Dimension, Fraction};
/// let metre = Unit::new(Dimension::LENGTH, Fraction::ONE, 0)?;
/// assert_eq!(metre.dimension(), Dimension::LENGTH);
/// # Ok::<(), ricemath_units_glue::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit {
    dimension: Dimension,
    factor: Fraction,
    pi: i32,
    offset: Fraction,
    value: f64,
}

impl Unit {
    /// The unit 1 (a pure number).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_units_glue::{Unit, Dimension};
    /// assert_eq!(Unit::ONE.dimension(), Dimension::DIMENSIONLESS);
    /// ```
    pub const ONE: Self = Self::from_parts(
        Dimension::DIMENSIONLESS,
        Fraction::ONE,
        0,
        Fraction::ZERO,
        1.0,
    );

    /// A unit of the generated tables; the generator computes `value` by the method of
    /// [`factor_value`].
    pub(crate) const fn from_parts(
        dimension: Dimension,
        factor: Fraction,
        pi: i32,
        offset: Fraction,
        value: f64,
    ) -> Self {
        Self {
            dimension,
            factor,
            pi,
            offset,
            value,
        }
    }

    /// The linear unit `factor * pi^pi` times the coherent SI unit of `dimension`.
    ///
    /// # Usage
    ///
    /// Use to define a custom linear unit; use [`crate::find_unit`] for a table unit
    /// or [`crate::parse_unit`] for a compound expression. `dimension` holds seven
    /// `i32` SI exponents; `factor` is a positive exact scale relative to coherent SI,
    /// and `pi` must be in `-4..=4`. The offset is always zero: this constructor
    /// cannot define an absolute `degC` or `degF` scale. Use [`crate::factor_value`]
    /// to check whether the scale also fits the normal `f32` range.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`factor`) when the factor is not greater than 0;
    /// [`Error::NoValue`] when `|pi| > 4` ([`MAX_UNIT_PI`]).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_units_glue::{Unit, Dimension, Fraction, find_unit};
    /// let inch = Unit::new(Dimension::LENGTH, Fraction::new(127, 5000).unwrap(), 0).unwrap();
    /// assert_eq!(inch, find_unit("in").unwrap());
    /// ```
    ///
    /// # See also
    ///
    /// [`crate::find_unit`] looks up named units; [`crate::product`] combines linear units;
    /// [`crate::factor_value`] evaluates a scale in either float type.
    /// # References
    ///
    /// - Method: `docs/methods/unit.md#unitnew`.
    pub fn new(dimension: Dimension, factor: Fraction, pi: i32) -> Result<Self, Error> {
        if !factor.is_positive() {
            return Err(invalid("factor", "must be greater than 0"));
        }
        let value = factor_value::<f64>(factor, pi)?;
        Ok(Self::from_parts(
            dimension,
            factor,
            pi,
            Fraction::ZERO,
            value,
        ))
    }

    /// The dimension.
    /// # Usage
    /// Read this value without changing the receiver.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; assert_eq!(Unit::ONE.dimension(), Dimension::DIMENSIONLESS);
    /// # See also
    /// [`Self::new`].
    /// # References
    ///
    /// - Method: `docs/methods/unit.md#unitdimension`.
    #[must_use]
    pub const fn dimension(&self) -> Dimension {
        self.dimension
    }

    /// The exact rational part of the factor (greater than 0).
    /// # Usage
    /// Read this value without changing the receiver.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; assert_eq!(Unit::ONE.factor(), Fraction::ONE);
    /// # See also
    /// [`Self::new`].
    /// # References
    ///
    /// - Method: `docs/methods/unit.md#unitdimension`.
    #[must_use]
    pub const fn factor(&self) -> Fraction {
        self.factor
    }

    /// The power of pi in the factor (0 for every unit but the degree of angle and its
    /// powers).
    /// # Usage
    /// Inspect the integer exponent when evaluating the exact scale.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; assert_eq!(Unit::ONE.pi(), 0);
    /// # See also
    /// [`Self::new`].
    /// # References
    ///
    /// - Method: `docs/methods/unit.md#unitdimension`.
    #[must_use]
    pub const fn pi(&self) -> i32 {
        self.pi
    }

    /// The exact offset (0 for a linear unit).
    /// # Usage
    /// Read this value without changing the receiver.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; assert_eq!(Unit::ONE.offset(), Fraction::ZERO);
    /// # See also
    /// [`Self::new`].
    /// # References
    ///
    /// - Method: `docs/methods/unit.md#unitdimension`.
    #[must_use]
    pub const fn offset(&self) -> Fraction {
        self.offset
    }

    /// The factor as `f64`: the rational part rounded to nearest, times `pi^pi` rounded to
    /// nearest, rounded (the method of [`crate::algebra::factor_value`]).
    /// # Usage
    /// Read the cached scale for calculations in `f64`.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; assert_eq!(Unit::ONE.value(), 1.0);
    /// # See also
    /// [`Self::new`].
    /// # References
    ///
    /// - Method: `docs/methods/unit.md#unitdimension`.
    #[must_use]
    pub const fn value(&self) -> f64 {
        self.value
    }

    /// True for an absolute temperature scale with an offset (`degC`, `degF`).
    /// # Usage
    /// Read this value without changing the receiver.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; assert!(!Unit::ONE.is_affine());
    /// # See also
    /// [`Self::new`].
    /// # References
    ///
    /// - Method: `docs/methods/unit.md#unitdimension`.
    #[must_use]
    pub const fn is_affine(&self) -> bool {
        !self.offset.is_zero()
    }
}

/// The factor `r * pi^pi` as a value of `T`: `r` rounded to nearest, times `pi^pi` rounded to
/// nearest (from the tables), rounded; one rounding when `pi` is 0.
pub(crate) fn factor_value<T: Float>(r: Fraction, pi: i32) -> Result<T, Error> {
    if pi.unsigned_abs() > MAX_UNIT_PI.unsigned_abs() {
        return Err(Error::NoValue {
            reason: "the power of pi of the unit is larger than 4",
        });
    }
    scaled_value(r, pi)
}

/// `r * pi^pi` in `T` by the method of [`factor_value`], for `|pi| <= 8` (a ratio of two
/// units); `NoValue` when a step is not a finite normal value.
pub(crate) fn scaled_value<T: Float>(r: Fraction, pi: i32) -> Result<T, Error> {
    let x = T::from_fraction(r).ok_or_else(not_finite)?;
    if pi == 0 {
        return Ok(x);
    }
    if pi.unsigned_abs() > MAX_PI_POWER.unsigned_abs() {
        return Err(not_finite());
    }
    let y = x * T::pi_power(pi).ok_or_else(not_finite)?;
    if y.is_finite() && y.abs() >= T::MIN_POSITIVE {
        Ok(y)
    } else {
        Err(not_finite())
    }
}

/// The exact map from one unit to another: a value `v` in the first unit is
/// `(v - zero) * ratio * pi^pi` in the second unit. Made by [`crate::algebra::conversion`].
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::{conversion, Unit, Conversion, Fraction};
/// let map: Conversion = conversion(&Unit::ONE, &Unit::ONE)?;
/// assert_eq!(map.ratio(), Fraction::ONE);
/// # Ok::<(), ricemath_units_glue::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conversion {
    ratio: Fraction,
    pi: i32,
    zero: Fraction,
}

impl Conversion {
    /// The map with the parts `ratio`, `pi` and `zero`.
    pub(crate) const fn new(ratio: Fraction, pi: i32, zero: Fraction) -> Self {
        Self { ratio, pi, zero }
    }

    /// The exact rational part of the ratio of the factors (greater than 0).
    /// # Usage
    /// Read this value without changing the receiver.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; assert_eq!(conversion(&Unit::ONE, &Unit::ONE).unwrap().ratio(), Fraction::ONE);
    /// # See also
    /// [`crate::conversion`].
    /// # References
    ///
    /// - Method: `docs/methods/unit.md#conversionratio`.
    #[must_use]
    pub const fn ratio(&self) -> Fraction {
        self.ratio
    }

    /// The power of pi of the ratio of the factors.
    /// # Usage
    /// Read this value without changing the receiver.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; assert_eq!(conversion(&Unit::ONE, &Unit::ONE).unwrap().pi(), 0);
    /// # See also
    /// [`crate::conversion`].
    /// # References
    ///
    /// - Method: `docs/methods/unit.md#conversionratio`.
    #[must_use]
    pub const fn pi(&self) -> i32 {
        self.pi
    }

    /// The value in the first unit that is 0 in the second unit (0 between linear units).
    /// # Usage
    /// Read this value without changing the receiver.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; assert_eq!(conversion(&Unit::ONE, &Unit::ONE).unwrap().zero(), Fraction::ZERO);
    /// # See also
    /// [`crate::conversion`].
    /// # References
    ///
    /// - Method: `docs/methods/unit.md#conversionratio`.
    #[must_use]
    pub const fn zero(&self) -> Fraction {
        self.zero
    }
}

#[cfg(test)]
mod tests {
    use super::{Conversion, Unit, factor_value, scaled_value};
    use crate::{Dimension, Error, Fraction};

    #[test]
    fn new_units() {
        let r = Fraction::new(127, 5000).unwrap_or(Fraction::ONE);
        let inch = Unit::new(Dimension::LENGTH, r, 0);
        assert!(inch.is_ok_and(|u| u.value().to_bits() == 0.0254_f64.to_bits()));
        assert!(matches!(
            Unit::new(Dimension::LENGTH, Fraction::ZERO, 0),
            Err(Error::InvalidInput { name: "factor", .. })
        ));
        assert!(matches!(
            Unit::new(Dimension::LENGTH, Fraction::ONE, 5),
            Err(Error::NoValue { .. })
        ));
        let u = Unit::ONE;
        assert!(!u.is_affine() && u.pi() == 0 && u.offset().is_zero());
        assert_eq!(u.factor(), Fraction::ONE);
        assert_eq!(u.dimension(), Dimension::DIMENSIONLESS);
        let c = Conversion::new(Fraction::ONE, 1, Fraction::ZERO);
        assert_eq!(
            (c.ratio(), c.pi(), c.zero()),
            (Fraction::ONE, 1, Fraction::ZERO)
        );
    }

    #[test]
    fn values_of_factors() {
        let pi = factor_value::<f64>(Fraction::ONE, 1);
        assert!(pi.is_ok_and(|v| v.to_bits() == core::f64::consts::PI.to_bits()));
        assert!(factor_value::<f32>(Fraction::ONE, -5).is_err());
        assert!(scaled_value::<f32>(Fraction::ONE, -8).is_ok());
        assert!(scaled_value::<f32>(Fraction::ONE, 9).is_err());
    }
}
