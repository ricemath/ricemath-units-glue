//! Units at the edge of the ricemath crates: exact unit definitions, a parser of unit text, the
//! conversion of `f32` and `f64` values with a dimension check, and a table of the units that
//! the specs of other ricemath crates state for their arguments.
//!
//! Release 0.1 holds the [`Dimension`] type (the exponents of the seven SI base units, `const`
//! arithmetic), the [`Unit`] type (an exact rational factor, an integer power of pi for the
//! degree of angle, an exact offset for the absolute temperature scales, and the factor as
//! `f64`), the unit table [`UNITS`] (the SI base units, the 22 SI derived units with special
//! names, the 24 SI prefixes [`PREFIXES`], and the non-SI units of the engineering crates:
//! inch, foot, mile, pound, pound-force, psi, atm, bar, torr, mmHg, `BTU_IT`, `cal_IT`, kWh,
//! horsepower, US gallon, litre, degree, minute, hour, day, Rankine, Fahrenheit and the
//! temperature differences), the unit algebra, the lookup and the parser of unit text, the
//! conversion of values (also of slices in place), and the spec-signature table [`ARGUMENTS`].
//!
//! The public functions are available at the crate root and through their modules, for
//! example `ricemath_units_glue::product` and `ricemath_units_glue::algebra::product`.
//!
//! It is not a typed quantity system (for that, use the crate `uom`): values are plain `f32`
//! and `f64`, and a unit is a run-time value. Every factor is exact (`i128` rational numbers);
//! a float result has a stated bound. It is `no_std` without the default feature `std`. It
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! It allocates nothing. The one float function that is not IEEE arithmetic (`ldexp`) goes
//! through `libm`, so results are the same bits on every platform. The crate depends on `libm`
//! for elementary floating-point functions and on `ricemath-core` for shared fractions,
//! uncertainty types and bulk statistics.
//!
//! ```
//! use ricemath_units_glue::{product, quotient, power, root, factor_value, conversion,
//!     find_unit, find_prefix, convert, convert_exact, converter, convert_slice, Converter,
//!     format_base, symbol_of, arguments, find_argument, check_argument, parse_unit,
//!     convert_text};
//! ```
//!
//! ```
//! use ricemath_units_glue::algebra::{conversion, factor_value, power, product};
//! use ricemath_units_glue::{Dimension, UNITS};
//! let unit = |s: &str| UNITS.iter().find(|d| d.symbol == s).map(|d| d.unit).unwrap();
//! // psi = lbf / in^2 (exact), about 6894.757 Pa.
//! let psi = product(&unit("lbf"), &power(&unit("in"), -2).unwrap()).unwrap();
//! assert_eq!(psi, unit("psi"));
//! assert_eq!(psi.dimension(), Dimension::PRESSURE);
//! let pa: f64 = factor_value(&psi).unwrap();
//! assert!((pa - 6894.757).abs() < 1e-3);
//! // 1 atm is exactly 760 torr.
//! let c = conversion(&unit("atm"), &unit("torr")).unwrap();
//! assert_eq!((c.ratio().numer(), c.ratio().denom()), (760, 1));
//! ```
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
mod number;
mod raw;

pub mod dimension;
pub mod generated;
pub mod rational;
pub mod table;
pub mod unit;

pub mod algebra;
pub mod batch;
pub mod bulk;
pub mod convert;
pub mod format;
pub mod lookup;
pub mod parse;
pub mod signature;
pub mod uncertain;
pub mod whole_task;

pub use dimension::{BASE_COUNT, BASE_UNITS, Dimension};
pub use error::Error;
pub use float::{Float, MAX_PI_POWER};
/// Stated argument-unit metadata from the pinned signature specs.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::ARGUMENTS;
/// assert!(ARGUMENTS.iter().all(|row| !row.expression.is_empty()));
/// ```
pub use generated::signatures::ARGUMENTS;
/// Exact unit and decimal-prefix tables.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::{UNITS, PREFIXES};
/// assert!(UNITS.iter().any(|row| row.symbol == "m"));
/// assert!(PREFIXES.iter().any(|row| row.symbol == "k" && row.exponent == 3));
/// ```
pub use generated::units::{PREFIXES, UNITS};
pub use number::ExactNumber;
pub use rational::Fraction;

/// The old name of [`Fraction`], kept so that a type name in user code still builds.
#[deprecated(
    since = "0.2.0",
    note = "use `Fraction`, the shared type of ricemath-core"
)]
pub type Rational = Fraction;
pub use table::{Argument, Kind, Prefix, Role, UnitDef};
pub use unit::{Conversion, MAX_UNIT_PI, Unit};

// Root-level re-exports of the public functions and the reusable converter.
pub use algebra::{conversion, factor_value, power, product, quotient, root};
pub use batch::{Converter, convert_slice, converter};
pub use convert::{convert, convert_exact, convert_ratio};
pub use format::{format_base, symbol_of};
pub use lookup::{find_prefix, find_unit};
pub use parse::{convert_text, convert_text_ratio, parse_unit};
pub use signature::{arguments, check_argument, find_argument};

/// The crate version, from `Cargo.toml`.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_units_glue::VERSION, env!("CARGO_PKG_VERSION"));
/// ```
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
