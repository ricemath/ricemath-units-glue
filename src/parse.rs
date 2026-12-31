//! The parser of unit text (`kg*m/s^2`, `W/(m^2*K)`, `BTU_IT/(h*ft^2*delta_degF)`), and the
//! conversion of a value between two unit texts.
//!
//! Status: implemented. Row `UNIT-PARSER` wrote this module and its test file `tests/parse.rs`,
//! and set `status: implemented` in `spec/parse.yaml`.
//!
//! Functions to write (keep the signatures exactly; the spec file holds the rules, the
//! citations and the routes):
//!
//! ```text
//! pub fn parse_unit(text: &str) -> Result<Unit, Error>
//! pub fn convert_text<T: Float>(value: T, from: &str, to: &str) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture |
//! |---|---|---|
//! | `spec/parse.yaml` | `parse_unit`, `convert_text` | `exact.tsv parse_unit`, `values.tsv convert_text` (and `values_f32.tsv`) |
//!
//! The grammar (design point G7 of `PLAN.md`); positions are byte offsets in `text`:
//!
//! ```text
//! text    := ws expr ws
//! expr    := term (ws ('*' | '/') term)*     left to right: a/b*c is (a/b)*c
//! term    := atom (ws '^' ws int)?           a^2^3 is a Syntax error at the second '^'
//! atom    := ws (symbol | '1' | '(' expr ws ')')
//! int     := ('+' | '-')? digit+             no space after the sign; |value| <= 99
//! symbol  := (ASCII letter | '_' | 'µ' U+00B5)+    no digits: "m2" is m and then a Syntax error
//! ws      := ' '*                            only U+0020
//! ```
//!
//! ```text
//! 1. Affine rule: when the text without its leading and trailing spaces is exactly the
//!    symbol of an affine unit of crate::UNITS (degC, degF), return that unit. Any other
//!    symbol that names an affine unit gives Error::AffineInCompound { position } (also
//!    "(degC)" and "degC^1"; use delta_degC or delta_degF in a compound).
//! 2. Each symbol is read whole (the longest run of symbol characters) and resolved at once
//!    with crate::lookup::find_unit; its errors get the byte offset of the symbol as position.
//! 3. Evaluate left to right as you read: each '*', '/' and '^' is applied with
//!    crate::algebra::{product, quotient, power} as soon as its right operand is complete; the
//!    first error met is returned (NoValue of the algebra included).
//! 4. Syntax errors, with the position of the first byte that the grammar does not accept: an
//!    empty text or a missing operand (the position where the atom should start, after the
//!    spaces), a missing ')' (the position where it should be), a byte after a complete
//!    expression (its position), '^' without an int (the position after '^' and its spaces),
//!    a sign without a digit (the position after the sign). Exception: an exponent with
//!    |value| > 99 is a Syntax error at the first byte of the int (its sign or first digit).
//! 5. At most 8 parentheses open at a time: a 9th '(' is a Syntax error at its position.
//! ```
//!
//! `convert_text`: in this order: `value` not finite: `InvalidInput` "value"; `parse_unit(from)`
//! (its errors, positions in `from`); `parse_unit(to)` (positions in `to`); then
//! `crate::convert::convert(value, &from_unit, &to_unit)`.

use crate::algebra::{power, product, quotient};
use crate::convert::convert;
use crate::error::{Error, invalid};
use crate::float::Float;
use crate::generated::units::UNITS;
use crate::lookup::find_unit;
use crate::unit::Unit;

/// The most parentheses open at a time.
const MAX_DEPTH: usize = 8;
/// The largest absolute value of an exponent.
const MAX_EXPONENT: u32 = 99;

/// The state of the recursive descent: the text, the byte offset and the open parentheses.
struct Parser<'a> {
    text: &'a str,
    pos: usize,
    depth: usize,
}

const fn syntax(position: usize, reason: &'static str) -> Error {
    Error::Syntax { position, reason }
}

/// `true` for the first byte of a symbol character (the lead byte of `µ` included).
const fn symbol_byte(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b == 0xC2
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while self.peek() == Some(b' ') {
            self.pos += 1;
        }
    }

    /// The end of the symbol that starts at `self.pos`: ASCII letters, `_` and `µ` (C2 B5).
    fn symbol_end(&self) -> usize {
        let bytes = self.text.as_bytes();
        let mut end = self.pos;
        while let Some(&b) = bytes.get(end) {
            if b == 0xC2 && bytes.get(end + 1) == Some(&0xB5) {
                end += 2;
            } else if b != 0xC2 && symbol_byte(b) {
                end += 1;
            } else {
                break;
            }
        }
        end
    }

    fn symbol(&mut self) -> Result<Unit, Error> {
        let start = self.pos;
        let end = self.symbol_end();
        let name = self.text.get(start..end).unwrap_or("");
        let found = find_unit(name).map_err(|e| match e {
            Error::UnknownUnit { position } => Error::UnknownUnit {
                position: position + start,
            },
            Error::PrefixNotAllowed { position } => Error::PrefixNotAllowed {
                position: position + start,
            },
            other => other,
        })?;
        if found.is_affine() {
            return Err(Error::AffineInCompound { position: start });
        }
        self.pos = end;
        Ok(found)
    }

    fn atom(&mut self) -> Result<Unit, Error> {
        self.skip_ws();
        match self.peek() {
            Some(b'1') => {
                self.pos += 1;
                Ok(Unit::ONE)
            }
            Some(b'(') => {
                if self.depth >= MAX_DEPTH {
                    return Err(syntax(self.pos, "more than 8 open parentheses"));
                }
                self.pos += 1;
                self.depth += 1;
                let inner = self.expr()?;
                self.skip_ws();
                if self.peek() != Some(b')') {
                    return Err(syntax(self.pos, "missing ')'"));
                }
                self.pos += 1;
                self.depth -= 1;
                Ok(inner)
            }
            Some(b) if symbol_byte(b) && self.symbol_end() > self.pos => self.symbol(),
            _ => Err(syntax(self.pos, "a unit, '1' or '(' is expected")),
        }
    }

    fn int(&mut self) -> Result<i32, Error> {
        let first = self.pos;
        let negative = self.peek() == Some(b'-');
        if negative || self.peek() == Some(b'+') {
            self.pos += 1;
        }
        let mut value = 0_u32;
        let mut digits = 0_usize;
        while let Some(d) = self.peek().filter(u8::is_ascii_digit) {
            value = value.saturating_mul(10).saturating_add(u32::from(d - b'0'));
            value = value.min(MAX_EXPONENT + 1);
            digits += 1;
            self.pos += 1;
        }
        if digits == 0 {
            return Err(syntax(self.pos, "an integer exponent is expected"));
        }
        if value > MAX_EXPONENT {
            return Err(syntax(first, "the exponent is larger than 99"));
        }
        let k = i32::try_from(value).map_err(|_| syntax(first, "bad exponent"))?;
        Ok(if negative { -k } else { k })
    }

    fn term(&mut self) -> Result<Unit, Error> {
        let base = self.atom()?;
        self.skip_ws();
        if self.peek() != Some(b'^') {
            return Ok(base);
        }
        self.pos += 1;
        self.skip_ws();
        let k = self.int()?;
        power(&base, k)
    }

    fn expr(&mut self) -> Result<Unit, Error> {
        let mut acc = self.term()?;
        loop {
            self.skip_ws();
            match self.peek() {
                Some(b'*') => {
                    self.pos += 1;
                    let right = self.term()?;
                    acc = product(&acc, &right)?;
                }
                Some(b'/') => {
                    self.pos += 1;
                    let right = self.term()?;
                    acc = quotient(&acc, &right)?;
                }
                _ => return Ok(acc),
            }
        }
    }
}

/// The unit of a unit text such as `kg*m/s^2`, `W/(m^2*K)` or `lbf/in^2`.
/// # Usage
///
/// Method: a recursive descent over the bytes, one function per rule of the grammar in the
/// module doc, with at most 8 open parentheses. Each symbol is resolved with
/// [`find_unit`]; `*`, `/` and `^` are applied as they are read with
/// the algebra. Rules: when the text, without its outer spaces, is exactly an affine unit
/// (`degC`, `degF`) that unit is returned; an affine unit anywhere else is an error.
///
/// # Errors
///
/// [`Error::Syntax`] at the first byte that the grammar does not accept (also a 9th open
/// parenthesis and an exponent above 99); [`Error::UnknownUnit`] and
/// [`Error::PrefixNotAllowed`] at the byte offset of the symbol; [`Error::AffineInCompound`]
/// at the symbol of an affine unit inside an expression; the errors of the algebra
/// ([`Error::NoValue`]).
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::parse::parse_unit;
/// use ricemath_units_glue::Dimension;
/// let newton = parse_unit("kg*m/s^2").unwrap();
/// assert_eq!(newton.dimension(), Dimension::FORCE);
/// assert!(parse_unit("m2").is_err());
/// ```
/// # How it fits
/// It calls [`crate::find_unit`] for each symbol and [`crate::product`], [`crate::quotient`] and [`crate::power`] for each operator. [`convert_text`] reads two texts and converts. The reader is a [recursive descent parser](https://en.wikipedia.org/wiki/Recursive_descent_parser).
///
/// # See also
/// [`convert_text`].
/// # References
///
/// - Method: `docs/methods/parse.md#parse_unit`.
pub fn parse_unit(text: &str) -> Result<Unit, Error> {
    let trimmed = text.trim_matches(' ');
    if let Some(row) = UNITS
        .iter()
        .find(|row| row.unit.is_affine() && row.symbol == trimmed)
    {
        return Ok(row.unit);
    }
    let mut parser = Parser {
        text,
        pos: 0,
        depth: 0,
    };
    let unit = parser.expr()?;
    parser.skip_ws();
    if parser.pos < text.len() {
        return Err(syntax(parser.pos, "unexpected byte after the expression"));
    }
    Ok(unit)
}

/// Converts `value` from the unit text `from` to the unit text `to`.
/// # Usage
///
/// Method: checks `value`, parses `from` and then `to` with [`parse_unit`], then calls
/// [`convert`].
///
/// # Errors
///
/// [`Error::InvalidInput`] (`value`) when `value` is not finite; the errors of
/// [`parse_unit`] (positions in `from`, then in `to`); the errors of [`convert`].
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::parse::convert_text;
/// let km = convert_text(1000.0_f64, "m", "km").unwrap();
/// assert!((km - 1.0).abs() < 1e-12);
/// ```
/// # How it fits
/// Use it for unit text from a person. Use [`crate::convert()`] when you hold the units. The method is [conversion of units](https://en.wikipedia.org/wiki/Conversion_of_units).
///
/// # See also
/// [`parse_unit`].
/// # References
///
/// - Same method as `convert`.
pub fn convert_text<T: Float>(value: T, from: &str, to: &str) -> Result<T, Error> {
    if !value.is_finite() {
        return Err(invalid("value", "must be finite"));
    }
    let a = parse_unit(from)?;
    let b = parse_unit(to)?;
    convert(value, &a, &b)
}

#[rustfmt::skip]
#[path = "generated/parse.rs"]
mod forms;
pub use forms::*;///
/// ```
/// use ricemath_units_glue::*;
/// assert_eq!(convert_text(32.0_f32, "degF", "degC")?, 0.0_f32);
/// # Ok::<(), Error>(())
/// ```

