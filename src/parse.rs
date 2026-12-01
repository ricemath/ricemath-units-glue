//! The parser of unit text (`kg*m/s^2`, `W/(m^2*K)`, `BTU_IT/(h*ft^2*delta_degF)`), and the
//! conversion of a value between two unit texts.
//!
//! Status: planned. Row `UNIT-PARSER` writes this module and its test file `tests/parse.rs`,
//! and sets `status: implemented` in `spec/parse.yaml`. Nothing else is in this file yet.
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
