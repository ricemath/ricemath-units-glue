//! The dimension of a quantity: the exponents of the seven SI base units.
//!
//! Design point G2 (`PLAN.md`). The order of the exponents is fixed: mass (kg), length (m),
//! time (s), electric current (A), thermodynamic temperature (K), amount of substance (mol),
//! luminous intensity (cd). The exponents are integers (`i32`). Every operation is a `const fn`
//! and is checked: it gives [`Error::NoValue`] when an exponent leaves `i32`.

use crate::error::{Error, invalid, too_large};

/// The number of base units (7).
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_units_glue::BASE_COUNT, 7);
/// ```
pub const BASE_COUNT: usize = 7;

/// The symbols of the SI base units, in the order of the exponents.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_units_glue::BASE_UNITS, ["kg", "m", "s", "A", "K", "mol", "cd"]);
/// ```
pub const BASE_UNITS: [&str; BASE_COUNT] = ["kg", "m", "s", "A", "K", "mol", "cd"];

/// The dimension of a quantity: `kg^e0 m^e1 s^e2 A^e3 K^e4 mol^e5 cd^e6`.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::Dimension;
/// let d = Dimension { exponents: [0, 1, 0, 0, 0, 0, 0] };
/// assert_eq!(d, Dimension::LENGTH);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Dimension {
    /// The exponents of `kg, m, s, A, K, mol, cd`, in this order.
    pub exponents: [i32; BASE_COUNT],
}

impl Dimension {
    /// The dimension of a pure number (also of the radian and the steradian).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_units_glue::Dimension;
    /// assert_eq!(Dimension::DIMENSIONLESS.exponents, [0, 0, 0, 0, 0, 0, 0]);
    /// ```
    pub const DIMENSIONLESS: Self = Self::new(0, 0, 0, 0, 0, 0, 0);
    /// Mass.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_units_glue::Dimension;
    /// assert_eq!(Dimension::MASS.exponents, [1, 0, 0, 0, 0, 0, 0]);
    /// ```
    pub const MASS: Self = Self::new(1, 0, 0, 0, 0, 0, 0);
    /// Length.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_units_glue::Dimension;
    /// assert_eq!(Dimension::LENGTH.exponents, [0, 1, 0, 0, 0, 0, 0]);
    /// ```
    pub const LENGTH: Self = Self::new(0, 1, 0, 0, 0, 0, 0);
    /// Time.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_units_glue::Dimension;
    /// assert_eq!(Dimension::TIME.exponents, [0, 0, 1, 0, 0, 0, 0]);
    /// ```
    pub const TIME: Self = Self::new(0, 0, 1, 0, 0, 0, 0);
    /// Electric current.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_units_glue::Dimension;
    /// assert_eq!(Dimension::CURRENT.exponents, [0, 0, 0, 1, 0, 0, 0]);
    /// ```
    pub const CURRENT: Self = Self::new(0, 0, 0, 1, 0, 0, 0);
    /// Thermodynamic temperature (and a temperature difference).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_units_glue::Dimension;
    /// assert_eq!(Dimension::TEMPERATURE.exponents, [0, 0, 0, 0, 1, 0, 0]);
    /// ```
    pub const TEMPERATURE: Self = Self::new(0, 0, 0, 0, 1, 0, 0);
    /// Amount of substance.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_units_glue::Dimension;
    /// assert_eq!(Dimension::AMOUNT.exponents, [0, 0, 0, 0, 0, 1, 0]);
    /// ```
    pub const AMOUNT: Self = Self::new(0, 0, 0, 0, 0, 1, 0);
    /// Luminous intensity.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_units_glue::Dimension;
    /// assert_eq!(Dimension::LUMINOUS_INTENSITY.exponents, [0, 0, 0, 0, 0, 0, 1]);
    /// ```
    pub const LUMINOUS_INTENSITY: Self = Self::new(0, 0, 0, 0, 0, 0, 1);
    /// Area, `m^2`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_units_glue::Dimension;
    /// assert_eq!(Dimension::AREA.exponents, [0, 2, 0, 0, 0, 0, 0]);
    /// ```
    pub const AREA: Self = Self::new(0, 2, 0, 0, 0, 0, 0);
    /// Volume, `m^3`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_units_glue::Dimension;
    /// assert_eq!(Dimension::VOLUME.exponents, [0, 3, 0, 0, 0, 0, 0]);
    /// ```
    pub const VOLUME: Self = Self::new(0, 3, 0, 0, 0, 0, 0);
    /// Speed, `m s^-1`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_units_glue::Dimension;
    /// assert_eq!(Dimension::SPEED.exponents, [0, 1, -1, 0, 0, 0, 0]);
    /// ```
    pub const SPEED: Self = Self::new(0, 1, -1, 0, 0, 0, 0);
    /// Force, `kg m s^-2`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_units_glue::Dimension;
    /// assert_eq!(Dimension::FORCE.exponents, [1, 1, -2, 0, 0, 0, 0]);
    /// ```
    pub const FORCE: Self = Self::new(1, 1, -2, 0, 0, 0, 0);
    /// Pressure and stress, `kg m^-1 s^-2`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_units_glue::Dimension;
    /// assert_eq!(Dimension::PRESSURE.exponents, [1, -1, -2, 0, 0, 0, 0]);
    /// ```
    pub const PRESSURE: Self = Self::new(1, -1, -2, 0, 0, 0, 0);
    /// Energy, `kg m^2 s^-2`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_units_glue::Dimension;
    /// assert_eq!(Dimension::ENERGY.exponents, [1, 2, -2, 0, 0, 0, 0]);
    /// ```
    pub const ENERGY: Self = Self::new(1, 2, -2, 0, 0, 0, 0);
    /// Power, `kg m^2 s^-3`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_units_glue::Dimension;
    /// assert_eq!(Dimension::POWER.exponents, [1, 2, -3, 0, 0, 0, 0]);
    /// ```
    pub const POWER: Self = Self::new(1, 2, -3, 0, 0, 0, 0);

    /// The dimension `kg^m m^l s^t A^i K^theta mol^n cd^j`.
    /// # Usage
    /// Use the fixed SI exponent order to describe or inspect a dimension.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; let d = Dimension::new(0, 1, 0, 0, 0, 0, 0); assert_eq!(d, Dimension::LENGTH);
    /// # See also
    /// [`Self::is_dimensionless`].
    /// # References
    ///
    /// - Method: `docs/methods/dimension.md#dimensionnew`.
    #[must_use]
    pub const fn new(m: i32, l: i32, t: i32, i: i32, theta: i32, n: i32, j: i32) -> Self {
        Self {
            exponents: [m, l, t, i, theta, n, j],
        }
    }

    /// True when every exponent is 0.
    /// # Usage
    /// Read this value without changing the receiver.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; assert!(Dimension::DIMENSIONLESS.is_dimensionless());
    /// # See also
    /// [`Self::new`].
    /// # References
    ///
    /// - Method: `docs/methods/dimension.md#dimensionis_dimensionless`.
    #[must_use]
    pub const fn is_dimensionless(self) -> bool {
        let [a, b, c, d, e, f, g] = self.exponents;
        a == 0 && b == 0 && c == 0 && d == 0 && e == 0 && f == 0 && g == 0
    }

    /// Applies `op` to each pair of exponents, checked.
    const fn apply(self, other: Self, op: Op) -> Result<Self, Error> {
        let [a0, a1, a2, a3, a4, a5, a6] = self.exponents;
        let [b0, b1, b2, b3, b4, b5, b6] = other.exponents;
        macro_rules! s {
            ($x:expr, $y:expr) => {
                match step($x, $y, op) {
                    Ok(v) => v,
                    Err(e) => return Err(e),
                }
            };
        }
        Ok(Self::new(
            s!(a0, b0),
            s!(a1, b1),
            s!(a2, b2),
            s!(a3, b3),
            s!(a4, b4),
            s!(a5, b5),
            s!(a6, b6),
        ))
    }

    /// The dimension of the product of two quantities (the exponents add).
    /// # Usage
    /// Combine dimensions with checked integer exponents.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when an exponent leaves `i32`.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; assert_eq!(Dimension::LENGTH.mul(Dimension::LENGTH).unwrap(), Dimension::AREA);
    /// # See also
    /// [`Self::div`].
    /// # References
    ///
    /// - Method: `docs/methods/dimension.md#dimensionmul`.
    pub const fn mul(self, other: Self) -> Result<Self, Error> {
        self.apply(other, Op::Add)
    }

    /// The dimension of the quotient `self / other` (the exponents subtract).
    /// # Usage
    /// Combine dimensions with checked integer exponents.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when an exponent leaves `i32`.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; assert_eq!(Dimension::LENGTH.div(Dimension::TIME).unwrap(), Dimension::SPEED);
    /// # See also
    /// [`Self::mul`].
    /// # References
    ///
    /// - Method: `docs/methods/dimension.md#dimensiondiv`.
    pub const fn div(self, other: Self) -> Result<Self, Error> {
        self.apply(other, Op::Sub)
    }

    /// The dimension of the power `self^p` (the exponents times `p`).
    /// # Usage
    /// Combine dimensions with checked integer exponents.
    ///
    /// # Errors
    ///
    /// [`Error::NoValue`] when an exponent leaves `i32`.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; assert_eq!(Dimension::LENGTH.powi(2).unwrap(), Dimension::AREA);
    /// # See also
    /// [`Self::pow_ratio`].
    /// # References
    ///
    /// - Method: `docs/methods/dimension.md#dimensionpowi`.
    pub const fn powi(self, p: i32) -> Result<Self, Error> {
        self.pow_ratio(p, 1)
    }

    /// The dimension of the rational power `self^(p/q)`: each exponent times `p`, divided by
    /// `q`. The result must be integral (`(m^2)^(1/2)` is `m`; `m^(1/2)` has no dimension of
    /// this type).
    /// # Usage
    /// Use rational powers when every resulting exponent is integral.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`] (`q`) when `q` is 0; [`Error::InvalidInput`] (`self`) when an
    /// exponent times `p` is not a multiple of `q`; [`Error::NoValue`] when an exponent times
    /// `p`, or the quotient, leaves `i32`.
    /// # Examples
    ///
    ///     use ricemath_units_glue::*; assert_eq!(Dimension::AREA.pow_ratio(1, 2).unwrap(), Dimension::LENGTH);
    /// # See also
    /// [`Self::powi`].
    /// # References
    ///
    /// - Method: `docs/methods/dimension.md#dimensionpow_ratio`.
    pub const fn pow_ratio(self, p: i32, q: i32) -> Result<Self, Error> {
        if q == 0 {
            return Err(invalid("q", "must not be 0"));
        }
        self.apply(Self::DIMENSIONLESS, Op::Ratio(p, q))
    }
}

/// The operation of [`Dimension::apply`] on one pair of exponents.
#[derive(Clone, Copy)]
enum Op {
    /// `x + y`.
    Add,
    /// `x - y`.
    Sub,
    /// `x * p / q` (`y` is not used); `q` is not 0.
    Ratio(i32, i32),
}

/// One checked step of [`Dimension::apply`].
const fn step(x: i32, y: i32, op: Op) -> Result<i32, Error> {
    let r = match op {
        Op::Add => x.checked_add(y),
        Op::Sub => x.checked_sub(y),
        Op::Ratio(p, q) => match x.checked_mul(p) {
            Some(e) => match e.checked_rem(q) {
                Some(0) => e.checked_div(q),
                Some(_) => {
                    return Err(invalid(
                        "self",
                        "the power is not integral for this dimension",
                    ));
                }
                None => None,
            },
            None => None,
        },
    };
    match r {
        Some(v) => Ok(v),
        None => Err(too_large()),
    }
}

#[cfg(test)]
mod tests {
    use super::{BASE_UNITS, Dimension};
    use crate::Error;

    #[test]
    fn derived_dimensions() {
        const AREA: Dimension = match Dimension::LENGTH.powi(2) {
            Ok(d) => d,
            Err(_) => Dimension::DIMENSIONLESS,
        };
        let p = Dimension::FORCE.div(Dimension::AREA);
        assert_eq!(p, Ok(Dimension::PRESSURE));
        assert_eq!(Dimension::LENGTH.powi(3), Ok(Dimension::VOLUME));
        assert_eq!(Dimension::ENERGY.div(Dimension::TIME), Ok(Dimension::POWER));
        assert_eq!(Dimension::SPEED.mul(Dimension::TIME), Ok(Dimension::LENGTH));
        assert!(Dimension::DIMENSIONLESS.is_dimensionless());
        assert!(!Dimension::FORCE.is_dimensionless());
        assert_eq!(BASE_UNITS.len(), 7);
        assert_eq!(Dimension::default(), Dimension::DIMENSIONLESS);
        assert_eq!(AREA, Dimension::AREA);
    }

    #[test]
    fn rational_powers() {
        assert_eq!(Dimension::AREA.pow_ratio(1, 2), Ok(Dimension::LENGTH));
        assert_eq!(Dimension::VOLUME.pow_ratio(2, 3), Ok(Dimension::AREA));
        assert_eq!(Dimension::AREA.pow_ratio(-3, -2), Ok(Dimension::VOLUME));
        assert!(matches!(
            Dimension::LENGTH.pow_ratio(1, 2),
            Err(Error::InvalidInput { name: "self", .. })
        ));
        assert!(matches!(
            Dimension::LENGTH.pow_ratio(1, 0),
            Err(Error::InvalidInput { name: "q", .. })
        ));
        assert!(Dimension::LENGTH.pow_ratio(i32::MIN, -1).is_err());
        assert_eq!(
            Dimension::LENGTH.pow_ratio(i32::MIN, 1),
            Ok(Dimension::new(0, i32::MIN, 0, 0, 0, 0, 0))
        );
        assert!(Dimension::LENGTH.pow_ratio(i32::MAX, 1).is_ok());
        assert!(Dimension::AREA.pow_ratio(i32::MAX, 2).is_err());
    }

    #[test]
    fn checked_exponents() {
        let big = Dimension::new(i32::MAX, 0, 0, 0, 0, 0, 0);
        assert!(matches!(
            big.mul(Dimension::MASS),
            Err(Error::NoValue { .. })
        ));
        assert!(
            Dimension::new(i32::MIN, 0, 0, 0, 0, 0, 0)
                .div(Dimension::MASS)
                .is_err()
        );
        assert!(Dimension::AREA.powi(i32::MAX).is_err());
        assert_eq!(
            Dimension::new(1, 2, 3, 4, 5, 6, 7).exponents,
            [1, 2, 3, 4, 5, 6, 7]
        );
    }
}
