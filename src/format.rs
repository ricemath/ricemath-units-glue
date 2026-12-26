//! The SI base form of a dimension as text, and the table symbol of a unit.
//!
//! Status: implemented. Row `BASE-FORMAT`; tests: `tests/format.rs`; spec: `spec/format.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the rules, the
//! citations and the routes):
//!
//! ```text
//! pub fn format_base(d: Dimension, buf: &mut [u8]) -> Result<&str, Error>
//! pub fn symbol_of(u: &Unit) -> Result<&'static str, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/format.yaml` | `format_base`, `symbol_of` | `exact.tsv format_base`, `symbol_of` |
//!
//! `format_base`: the symbols of `crate::dimension::BASE_UNITS` (`kg m s A K mol cd`) in this
//! order, only those with an exponent other than 0, joined by `*`. Exponent 1: the symbol
//! alone; any other exponent: the symbol, `^` and the decimal exponent with `-` for a negative
//! value and no `+` (for example `kg*m^-1*s^-2`, `m^-2147483648`). The dimensionless dimension
//! is `1`. The text is written to the start of `buf` and returned as `&str` (no allocation:
//! use `core::str::from_utf8` on the written part and map its error to `Error::NoValue`).
//! Input rule: the text fits in `buf` (`InvalidInput` with the name `buf`, "is too short for
//! the text"). The parser of the crate reads the text back: `parse_unit(format_base(d))` is
//! the coherent SI unit of `d` (factor 1).
//!
//! `symbol_of`: the symbol of the first row of `crate::UNITS` (in table order) whose unit is
//! equal to `u` (`==`: dimension, factor, power of pi, offset and value); else
//! `Error::InvalidInput { name: "u", reason: "no unit of the table is equal" }`. The first row
//! wins, so `L` (not `l`), `BTU_IT` (not `Btu`) and `lb` (not `lbm`) are returned.

use crate::dimension::{BASE_UNITS, Dimension};
use crate::error::{Error, invalid, too_large};
use crate::unit::Unit;

/// Writes a signed decimal exponent backwards into a local array, including `i32::MIN`.
fn exponent_text(exponent: i32, digits: &mut [u8; 11]) -> Result<&[u8], Error> {
    let mut magnitude = exponent.unsigned_abs();
    let mut start = digits.len();
    loop {
        start -= 1;
        let digit = u8::try_from(magnitude % 10).map_err(|_| too_large())?;
        *digits.get_mut(start).ok_or_else(too_large)? = b'0' + digit;
        magnitude /= 10;
        if magnitude == 0 {
            break;
        }
    }
    if exponent < 0 {
        start -= 1;
        *digits.get_mut(start).ok_or_else(too_large)? = b'-';
    }
    digits.get(start..).ok_or_else(too_large)
}

/// Appends bytes at the running position in the caller's checked buffer.
fn write_bytes(buf: &mut [u8], position: &mut usize, bytes: &[u8]) -> Result<(), Error> {
    let end = *position + bytes.len();
    buf.get_mut(*position..end)
        .ok_or_else(|| invalid("buf", "is too short for the text"))?
        .copy_from_slice(bytes);
    *position = end;
    Ok(())
}

/// Writes the SI base symbols in exponent order, joined by `*`, into the start of `buf`.
/// # Usage
/// Zero exponents are omitted; exponent 1 has no suffix; other exponents use `^` and
/// signed decimal digits. A dimensionless dimension gives `1`. Checks the required
/// capacity before writing, and returns the written part without allocation.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`buf`) when the text does not fit in the buffer.
/// [`Error::NoValue`] if the written bytes cannot be read as UTF-8.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::Dimension;
/// let mut buf = [0_u8; 32];
/// let text = ricemath_units_glue::format::format_base(Dimension::PRESSURE, &mut buf)?;
/// assert_eq!(text, "kg*m^-1*s^-2");
/// # Ok::<(), ricemath_units_glue::Error>(())
/// ```
/// # How it fits
/// Use [`symbol_of`] for the short table symbol. [`crate::parse_unit`] reads the text back. The text lists the [SI base units](https://en.wikipedia.org/wiki/SI_base_unit) with their exponents.
///
/// # See also
/// [`symbol_of`].
/// # References
///
/// - Method: `docs/methods/format.md#format_base`.
pub fn format_base(d: Dimension, buf: &mut [u8]) -> Result<&str, Error> {
    let mut digits = [0_u8; 11];
    let mut needed = 0;
    for (symbol, exponent) in BASE_UNITS.iter().zip(d.exponents) {
        if exponent != 0 {
            needed += usize::from(needed != 0) + symbol.len();
            if exponent != 1 {
                needed += 1 + exponent_text(exponent, &mut digits)?.len();
            }
        }
    }
    needed = needed.max(1);
    if buf.len() < needed {
        return Err(invalid("buf", "is too short for the text"));
    }

    let mut position = 0;
    for (symbol, exponent) in BASE_UNITS.iter().zip(d.exponents) {
        if exponent == 0 {
            continue;
        }
        if position != 0 {
            write_bytes(buf, &mut position, b"*")?;
        }
        write_bytes(buf, &mut position, symbol.as_bytes())?;
        if exponent != 1 {
            write_bytes(buf, &mut position, b"^")?;
            write_bytes(buf, &mut position, exponent_text(exponent, &mut digits)?)?;
        }
    }
    if position == 0 {
        write_bytes(buf, &mut position, b"1")?;
    }
    let written = buf.get(..position).ok_or_else(too_large)?;
    core::str::from_utf8(written).map_err(|_| Error::NoValue {
        reason: "the base form is not UTF-8",
    })
}

/// Returns the symbol of the first table row whose entire unit equals `u`.
/// # Usage
/// Equality includes dimension, factor, power of pi, offset and stored value.
/// Table order resolves aliases: `L`, `BTU_IT` and `lb` precede their aliases.
///
/// # Errors
///
/// [`Error::InvalidInput`] (`u`) when no unit of the table is equal.
/// # Examples
///
///     use ricemath_units_glue::*; assert_eq!(symbol_of(&find_unit("m").unwrap()).unwrap(), "m");
/// # How it fits
/// Call it on the result of [`crate::product`], [`crate::quotient`] or [`crate::power`]. It is the reverse of [`crate::find_unit`]. Use [`format_base`] when no table symbol exists.
///
/// # See also
/// [`format_base`].
/// # References
///
/// - Method: `docs/methods/format.md#symbol_of`.
/// - bipm2019 (Bureau International des Poids et Mesures, 2019): constants, locator missing; not read.
/// - Gap: the symbols of the table come from the SI Brochure and NIST SP 811; no source text was read.
pub fn symbol_of(u: &Unit) -> Result<&'static str, Error> {
    crate::UNITS
        .iter()
        .find(|row| row.unit == *u)
        .map(|row| row.symbol)
        .ok_or_else(|| invalid("u", "no unit of the table is equal"))
}

#[cfg(test)]
mod tests {
    use super::exponent_text;
    use crate::Error;

    /// Given zero and its neighbors, when encoded, then only negative values have a sign.
    #[test]
    fn exponent_sign_at_zero() -> Result<(), Error> {
        let mut digits = [b'?'; 11];
        for (exponent, expected) in [(-1, b"-1".as_slice()), (0, b"0"), (1, b"1")] {
            assert_eq!(exponent_text(exponent, &mut digits)?, expected);
        }
        Ok(())
    }
}
