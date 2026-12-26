//! The shared measured-value type of ricemath-core goes into the `_u` functions.

use num_core::Fraction;
use ricemath_units_glue::error::Error;
use ricemath_units_glue::uncertain::{Measured, convert_text_u};

#[test]
fn shared_measured_needs_no_conversion() {
    let m: num_core::measured::Measured<f64> = num_core::measured::Measured::new(1.0, 0.5).unwrap();
    let r = convert_text_u(m, "km", "m").unwrap();
    assert_eq!(r.std_dev(), 500.0);
}

#[test]
fn from_fraction_has_no_uncertainty() {
    let m = Measured::<f64>::from_fraction(Fraction::new(1, 3).unwrap()).unwrap();
    assert_eq!(m.std_dev(), 0.0);
    let r = convert_text_u(m, "m", "m").unwrap();
    assert_eq!(r.std_dev(), 0.0);
}

fn make() -> Result<Measured<f64>, Error> {
    Ok(Measured::new(1.0, -1.0)?)
}

#[test]
fn bad_std_dev_text_is_unchanged() {
    assert_eq!(
        make().unwrap_err().to_string(),
        "invalid input std_dev: must not be negative"
    );
}
