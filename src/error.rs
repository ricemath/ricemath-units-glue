//! The error type of every function.
//!
//! Design point G3 (`PLAN.md`). A function checks its arguments first, in the order of its
//! signature, and computes nothing before they pass. A position is the byte offset in the text
//! that the function read (UTF-8), counted from 0.

use core::fmt;

use crate::dimension::Dimension;

/// Why a function gave no value.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::{Error, Dimension};
/// let errors = [
///     Error::InvalidInput { name: "value", reason: "test input" },
///     Error::Syntax { position: 0, reason: "test syntax" },
///     Error::UnknownUnit { position: 0 },
///     Error::PrefixNotAllowed { position: 0 },
///     Error::AffineInCompound { position: 0 },
///     Error::DimensionMismatch { from: Dimension::LENGTH, to: Dimension::TIME },
///     Error::NoValue { reason: "test range" },
/// ];
/// for error in errors { assert!(!error.to_string().is_empty()); }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An argument is not valid: NaN, infinite, outside the domain of the function, an affine
    /// unit where the function needs a linear one, or a name that is not in a table. `name` is
    /// the argument as in the signature (`"value"`, `"a"`, `"krate"`).
    InvalidInput {
        /// The name of the argument, as in the signature.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The unit text does not follow the grammar (`spec/parse.yaml`).
    Syntax {
        /// The byte offset of the first byte that the grammar does not accept.
        position: usize,
        /// What is wrong.
        reason: &'static str,
    },
    /// A unit symbol is not in the unit table, also not as a prefix and a table symbol.
    UnknownUnit {
        /// The byte offset of the first byte of the symbol.
        position: usize,
    },
    /// A prefix stands before a unit that takes no prefix (`kft`, `mkg`, `kdegC`).
    PrefixNotAllowed {
        /// The byte offset of the first byte of the symbol.
        position: usize,
    },
    /// An affine unit (an absolute temperature scale with an offset: `degC`, `degF`) is part of
    /// a compound expression. Use `delta_degC` or `delta_degF` for a difference.
    AffineInCompound {
        /// The byte offset of the first byte of the symbol.
        position: usize,
    },
    /// The two units of a conversion or a check have different dimensions.
    DimensionMismatch {
        /// The dimension of the unit of the value.
        from: Dimension,
        /// The dimension of the target unit.
        to: Dimension,
    },
    /// The arguments are valid, but a result does not fit: an exact factor leaves `i128`, an
    /// exponent leaves `i32`, a power of pi leaves the tables, or a float result is not a
    /// finite (or not a normal) value of the type.
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::Syntax { position, reason } => {
                write!(f, "syntax error at byte {position}: {reason}")
            }
            Self::UnknownUnit { position } => write!(f, "unknown unit at byte {position}"),
            Self::PrefixNotAllowed { position } => {
                write!(f, "the unit at byte {position} takes no prefix")
            }
            Self::AffineInCompound { position } => write!(
                f,
                "the affine unit at byte {position} is in a compound expression (use delta_degC or delta_degF)"
            ),
            Self::DimensionMismatch { from, to } => write!(
                f,
                "dimension mismatch: {:?} and {:?}",
                from.exponents, to.exponents
            ),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error [`Error::InvalidInput`] with `name` and `reason`.
pub(crate) const fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error [`Error::NoValue`] of an exact result that does not fit in its integer type.
pub(crate) const fn too_large() -> Error {
    Error::NoValue {
        reason: "an exact result does not fit in its integer type",
    }
}

/// The error [`Error::NoValue`] of a float result that is not a finite normal value.
pub(crate) const fn not_finite() -> Error {
    Error::NoValue {
        reason: "the result is not a finite normal value of the type",
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, invalid, not_finite, too_large};

    #[test]
    fn constructors() {
        assert!(matches!(
            invalid("a", "r"),
            Error::InvalidInput { name: "a", .. }
        ));
        assert!(matches!(too_large(), Error::NoValue { .. }));
        assert!(matches!(not_finite(), Error::NoValue { .. }));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use crate::Dimension;
        use std::string::ToString;
        assert_eq!(invalid("l", "r").to_string(), "invalid input l: r");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let s = Error::Syntax {
            position: 3,
            reason: "r",
        };
        assert_eq!(s.to_string(), "syntax error at byte 3: r");
        assert_eq!(
            Error::UnknownUnit { position: 0 }.to_string(),
            "unknown unit at byte 0"
        );
        assert!(
            Error::PrefixNotAllowed { position: 1 }
                .to_string()
                .contains("no prefix")
        );
        assert!(
            Error::AffineInCompound { position: 2 }
                .to_string()
                .contains("delta_degC")
        );
        let m = Error::DimensionMismatch {
            from: Dimension::LENGTH,
            to: Dimension::TIME,
        };
        assert!(m.to_string().starts_with("dimension mismatch"));
        let e: &dyn core::error::Error = &m;
        assert!(e.source().is_none());
    }
}
