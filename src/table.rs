//! The row types of the generated tables: the unit table [`crate::UNITS`], the prefix table
//! [`crate::PREFIXES`] and the spec-signature table [`crate::ARGUMENTS`].
//!
//! The tables themselves are in `src/generated/` (made by the generators; do not edit).

use crate::unit::Unit;

/// The group of a unit in the table.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::Kind;
/// let groups = [Kind::SiBase, Kind::SiDerived, Kind::SiAccepted, Kind::Customary, Kind::Temperature];
/// assert_eq!(groups.len(), 5);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Kind {
    /// An SI base unit, and the gram (the unit that takes the prefixes of mass).
    SiBase,
    /// One of the 22 SI derived units with a special name (the degree Celsius included).
    SiDerived,
    /// A unit accepted for use with the SI (litre, bar, minute, hour, day, degree of angle).
    SiAccepted,
    /// A US customary, imperial or other non-SI unit of the engineering crates.
    Customary,
    /// The Rankine and Fahrenheit scales and the temperature difference units.
    Temperature,
}

/// One row of the unit table.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::{UnitDef, Unit, Kind};
/// let row = UnitDef { symbol: "1", name: "one", kind: Kind::SiDerived, prefixable: false, unit: Unit::ONE };
/// assert!(row.unit.dimension().is_dimensionless());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitDef {
    /// The symbol of the parser (ASCII letters and `_`; case-sensitive).
    pub symbol: &'static str,
    /// The name of the unit.
    pub name: &'static str,
    /// The group of the unit.
    pub kind: Kind,
    /// True when an SI prefix may stand before the symbol.
    pub prefixable: bool,
    /// The unit.
    pub unit: Unit,
}

/// One row of the prefix table: the factor is `10^exponent`.
///
/// Public fields are not validated against [`crate::PREFIXES`] when a record is constructed.
/// Any `i32` exponent can be stored; this does not guarantee a representable unit factor.
/// Use [`crate::find_prefix`] to obtain a supported table entry.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::Prefix;
/// let prefix = Prefix { symbol: "k", name: "kilo", exponent: 3 };
/// assert_eq!(prefix.exponent, 3);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Prefix {
    /// The symbol (`k`, `da`, `u` and `µ` for micro).
    pub symbol: &'static str,
    /// The name.
    pub name: &'static str,
    /// The power of ten.
    pub exponent: i32,
}

/// The role of an argument in a function signature.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::Role;
/// assert_ne!(Role::Input, Role::Output);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    /// An input of the function.
    Input,
    /// An output of the function.
    Output,
}

/// One row of the spec-signature table: an argument of a function of another ricemath crate,
/// with the unit that its spec states.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::{Argument, Role, Unit};
/// let row = Argument { krate: "example", function: "identity", variant: "si", role: Role::Input,
///     name: "ratio", stated: "1", expression: "1", unit: Unit::ONE };
/// assert!(row.unit.dimension().is_dimensionless());
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Argument {
    /// The package name of the crate (`ricemath-psychro`).
    pub krate: &'static str,
    /// The function name as the spec states it.
    pub function: &'static str,
    /// The variant as the spec states it (`si`, `ip`).
    pub variant: &'static str,
    /// Input or output.
    pub role: Role,
    /// The argument name as the spec states it.
    pub name: &'static str,
    /// The unit text as the spec states it (`ft3/lb`).
    pub stated: &'static str,
    /// The unit text in the grammar of this crate (`ft^3/lb`).
    pub expression: &'static str,
    /// The unit.
    pub unit: Unit,
}
