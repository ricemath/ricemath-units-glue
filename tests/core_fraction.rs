//! The fraction of this crate is the shared `num_core::Fraction`, and the limit cases of this
//! library stay as they were.

use num_core::Fraction as CoreFraction;
use ricemath_units_glue::{Error, Fraction, convert_exact, find_unit, rational};

fn takes_core(f: CoreFraction) -> (i128, i128) {
    (f.numer(), f.denom())
}

#[test]
fn a_fraction_of_this_library_is_a_core_fraction_with_no_conversion() -> Result<(), Error> {
    // Given a fraction from a public function, when it goes to a function of the core type,
    // then it builds with no conversion.
    let metre = find_unit("m")?;
    let km = find_unit("km")?;
    assert_eq!(takes_core(km.factor()), (1000, 1));
    assert_eq!(
        takes_core(convert_exact(Fraction::ONE, &km, &metre)?),
        (1000, 1)
    );
    assert_eq!(takes_core(rational::new(6, -4)?), (-3, 2));
    Ok(())
}

#[test]
fn the_numerator_i128_min_is_refused_at_the_edge() {
    // Given i128::MIN, when it enters a function of this library, then the error is NoValue.
    assert!(matches!(
        rational::new(i128::MIN, 1),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        rational::from_int(i128::MIN),
        Err(Error::NoValue { .. })
    ));
    let min = Fraction::from_int(i128::MIN);
    let m = find_unit("m");
    assert!(matches!(
        m.and_then(|m| convert_exact(min, &m, &m)),
        Err(Error::NoValue { .. })
    ));
    // The core type accepts it.
    assert_eq!(min.numer(), i128::MIN);
}

#[test]
fn zero_and_overflow_keep_the_errors_of_this_library() -> Result<(), Error> {
    assert!(matches!(
        rational::new(1, 0),
        Err(Error::InvalidInput { name: "den", .. })
    ));
    assert!(matches!(
        rational::recip(Fraction::ZERO),
        Err(Error::InvalidInput {
            name: "divisor",
            ..
        })
    ));
    assert!(matches!(
        rational::powi(Fraction::ZERO, -1),
        Err(Error::InvalidInput {
            name: "divisor",
            ..
        })
    ));
    let big = rational::new(i128::MAX, 1)?;
    assert!(matches!(
        rational::mul(big, rational::new(2, 1)?),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        rational::sub(big, rational::new(-1, 1)?),
        Err(Error::NoValue { .. })
    ));
    Ok(())
}

#[test]
fn the_old_name_is_a_deprecated_alias_at_each_public_path() -> Result<(), std::io::Error> {
    // Given user code that names `Rational`, when it builds, then it builds with a deprecation
    // warning: the alias at each public path carries `#[deprecated]` (the gate builds with
    // `-D warnings`, so a test cannot name it without a new lint exception).
    for path in ["src/lib.rs", "src/rational.rs"] {
        let text = std::fs::read_to_string(path)?;
        let at = text.find("type Rational = Fraction;");
        assert!(at.is_some(), "{path}: alias missing");
        let before = &text[..at.unwrap_or(0)];
        let line = before.rfind("#[deprecated").unwrap_or(0);
        assert!(
            before[line..].contains("deprecated"),
            "{path}: not deprecated"
        );
        assert!(
            !before[line..].contains("\n\n"),
            "{path}: attribute is not on the alias"
        );
    }
    Ok(())
}
