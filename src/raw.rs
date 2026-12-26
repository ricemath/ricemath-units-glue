//! The constructor of the generated tables: `Rational::raw(n, d)` of a reduced fraction.
//!
//! The generated files `src/generated/units.rs` and `src/generated/signatures.rs` keep their
//! text; they name this private type. It makes a `Fraction` (the shared type) in a `const`.

use num_core::Fraction;

/// A namespace for `raw`; it has no value.
pub(crate) enum Rational {}

impl Rational {
    /// The fraction `num/den` of a reduced pair from the generator (`den > 0`).
    pub(crate) const fn raw(num: i128, den: i128) -> Fraction {
        match Fraction::new(num, den) {
            Some(f) => f,
            None => Fraction::ZERO,
        }
    }
}
