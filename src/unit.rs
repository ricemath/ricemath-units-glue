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
use crate::rational::Rational;

/// The largest `|pi|` of a unit (the power of pi in its factor); design point G4.
pub const MAX_UNIT_PI: i32 = 4;

/// A unit of measurement: exact and immutable. Make one with the unit table
/// ([`crate::UNITS`]), the algebra ([`crate::algebra`]) or [`Unit::new`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit {
    dimension: Dimension,
    factor: Rational,
    pi: i32,
    offset: Rational,
    value: f64,
}

impl Unit {
    /// The unit 1 (a pure number).
    pub const ONE: Self = Self::from_parts(
        Dimension::DIMENSIONLESS,
        Rational::ONE,
        0,
        Rational::ZERO,
        1.0,
    );

    /// A unit of the generated tables; the generator computes `value` by the method of
    /// [`factor_value`].
    pub(crate) const fn from_parts(
        dimension: Dimension,
        factor: Rational,
        pi: i32,
        offset: Rational,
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
    /// use ricemath_units_glue::{Unit, Dimension, Rational, find_unit};
    /// let inch = Unit::new(Dimension::LENGTH, Rational::new(127, 5000).unwrap(), 0).unwrap();
    /// assert_eq!(inch, find_unit("in").unwrap());
    /// ```
    ///
    /// # See also
    ///
    /// [`crate::find_unit`] looks up named units; [`crate::product`] combines linear units;
    /// [`crate::factor_value`] evaluates a scale in either float type.
    pub fn new(dimension: Dimension, factor: Rational, pi: i32) -> Result<Self, Error> {
        if !factor.is_positive() {
            return Err(invalid("factor", "must be greater than 0"));
        }
        let value = factor_value::<f64>(factor, pi)?;
        Ok(Self::from_parts(
            dimension,
            factor,
            pi,
            Rational::ZERO,
            value,
        ))
    }

    /// The dimension.
    /// # Usage
    /// Read this value without changing the receiver.
    /// # Examples
    /// ```
    /// use ricemath_units_glue::*; assert_eq!(Unit::ONE.dimension(), Dimension::DIMENSIONLESS);
    /// ```
    /// # See also
    /// [`Self::new`].
    #[must_use]
    pub const fn dimension(&self) -> Dimension {
        self.dimension
    }

    /// The exact rational part of the factor (greater than 0).
    /// # Usage
    /// Read this value without changing the receiver.
    /// # Examples
    /// ```
    /// use ricemath_units_glue::*; assert_eq!(Unit::ONE.factor(), Rational::ONE);
    /// ```
    /// # See also
    /// [`Self::new`].
    #[must_use]
    pub const fn factor(&self) -> Rational {
        self.factor
    }

    /// The power of pi in the factor (0 for every unit but the degree of angle and its
    /// powers).
    /// # Usage
    /// Inspect the integer exponent when evaluating the exact scale.
    /// # Examples
    /// ```
    /// use ricemath_units_glue::*; assert_eq!(Unit::ONE.pi(), 0);
    /// ```
    /// # See also
    /// [`Self::new`].
    #[must_use]
    pub const fn pi(&self) -> i32 {
        self.pi
    }

    /// The exact offset (0 for a linear unit).
    /// # Usage
    /// Read this value without changing the receiver.
    /// # Examples
    /// ```
    /// use ricemath_units_glue::*; assert_eq!(Unit::ONE.offset(), Rational::ZERO);
    /// ```
    /// # See also
    /// [`Self::new`].
    #[must_use]
    pub const fn offset(&self) -> Rational {
        self.offset
    }

    /// The factor as `f64`: the rational part rounded to nearest, times `pi^pi` rounded to
    /// nearest, rounded (the method of [`crate::algebra::factor_value`]).
    /// # Usage
    /// Read the cached scale for calculations in `f64`.
    /// # Examples
    /// ```
    /// use ricemath_units_glue::*; assert_eq!(Unit::ONE.value(), 1.0);
    /// ```
    /// # See also
    /// [`Self::new`].
    #[must_use]
    pub const fn value(&self) -> f64 {
        self.value
    }

    /// True for an absolute temperature scale with an offset (`degC`, `degF`).
    /// # Usage
    /// Read this value without changing the receiver.
    /// # Examples
    /// ```
    /// use ricemath_units_glue::*; assert!(!Unit::ONE.is_affine());
    /// ```
    /// # See also
    /// [`Self::new`].
    #[must_use]
    pub const fn is_affine(&self) -> bool {
        !self.offset.is_zero()
    }
}

/// The factor `r * pi^pi` as a value of `T`: `r` rounded to nearest, times `pi^pi` rounded to
/// nearest (from the tables), rounded; one rounding when `pi` is 0.
pub(crate) fn factor_value<T: Float>(r: Rational, pi: i32) -> Result<T, Error> {
    if pi.unsigned_abs() > MAX_UNIT_PI.unsigned_abs() {
        return Err(Error::NoValue {
            reason: "the power of pi of the unit is larger than 4",
        });
    }
    scaled_value(r, pi)
}

/// `r * pi^pi` in `T` by the method of [`factor_value`], for `|pi| <= 8` (a ratio of two
/// units); `NoValue` when a step is not a finite normal value.
pub(crate) fn scaled_value<T: Float>(r: Rational, pi: i32) -> Result<T, Error> {
    let x = r.to_float::<T>().ok_or_else(not_finite)?;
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conversion {
    ratio: Rational,
    pi: i32,
    zero: Rational,
}

impl Conversion {
    /// The map with the parts `ratio`, `pi` and `zero`.
    pub(crate) const fn new(ratio: Rational, pi: i32, zero: Rational) -> Self {
        Self { ratio, pi, zero }
    }

    /// The exact rational part of the ratio of the factors (greater than 0).
    /// # Usage
    /// Read this value without changing the receiver.
    /// # Examples
    /// ```
    /// use ricemath_units_glue::*; assert_eq!(conversion(&Unit::ONE, &Unit::ONE)?.ratio(), Rational::ONE);
    /// # Ok::<(), Error>(())
    /// ```
    /// # See also
    /// [`crate::conversion`].
    #[must_use]
    pub const fn ratio(&self) -> Rational {
        self.ratio
    }

    /// The power of pi of the ratio of the factors.
    /// # Usage
    /// Read this value without changing the receiver.
    /// # Examples
    /// ```
    /// use ricemath_units_glue::*; assert_eq!(conversion(&Unit::ONE, &Unit::ONE)?.pi(), 0);
    /// # Ok::<(), Error>(())
    /// ```
    /// # See also
    /// [`crate::conversion`].
    #[must_use]
    pub const fn pi(&self) -> i32 {
        self.pi
    }

    /// The value in the first unit that is 0 in the second unit (0 between linear units).
    /// # Usage
    /// Read this value without changing the receiver.
    /// # Examples
    /// ```
    /// use ricemath_units_glue::*; assert_eq!(conversion(&Unit::ONE, &Unit::ONE)?.zero(), Rational::ZERO);
    /// # Ok::<(), Error>(())
    /// ```
    /// # See also
    /// [`crate::conversion`].
    #[must_use]
    pub const fn zero(&self) -> Rational {
        self.zero
    }
}

#[cfg(test)]
mod tests {
    use super::{Conversion, Unit, factor_value, scaled_value};
    use crate::{Dimension, Error, Rational};

    #[test]
    fn new_units() {
        let r = Rational::new(127, 5000).unwrap_or(Rational::ONE);
        let inch = Unit::new(Dimension::LENGTH, r, 0);
        assert!(inch.is_ok_and(|u| u.value().to_bits() == 0.0254_f64.to_bits()));
        assert!(matches!(
            Unit::new(Dimension::LENGTH, Rational::ZERO, 0),
            Err(Error::InvalidInput { name: "factor", .. })
        ));
        assert!(matches!(
            Unit::new(Dimension::LENGTH, Rational::ONE, 5),
            Err(Error::NoValue { .. })
        ));
        let u = Unit::ONE;
        assert!(!u.is_affine() && u.pi() == 0 && u.offset().is_zero());
        assert_eq!(u.factor(), Rational::ONE);
        assert_eq!(u.dimension(), Dimension::DIMENSIONLESS);
        let c = Conversion::new(Rational::ONE, 1, Rational::ZERO);
        assert_eq!(
            (c.ratio(), c.pi(), c.zero()),
            (Rational::ONE, 1, Rational::ZERO)
        );
    }

    #[test]
    fn values_of_factors() {
        let pi = factor_value::<f64>(Rational::ONE, 1);
        assert!(pi.is_ok_and(|v| v.to_bits() == core::f64::consts::PI.to_bits()));
        assert!(factor_value::<f32>(Rational::ONE, -5).is_err());
        assert!(scaled_value::<f32>(Rational::ONE, -8).is_ok());
        assert!(scaled_value::<f32>(Rational::ONE, 9).is_err());
    }
}
