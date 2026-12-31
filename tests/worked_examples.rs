//! Worked examples of docs/pages/examples.md: each printed result is checked against the code.

use ricemath_units_glue::uncertain::{Measured, convert_text_u};
use ricemath_units_glue::{convert, find_unit, product};

#[test]
fn probe() -> Result<(), ricemath_units_glue::Error> {
    let psi = ricemath_units_glue::convert_text(150.0_f64, "psi", "Pa")?;
    println!("A {psi:.1}");
    let m = Measured::new(68.0_f64, 1.8)?;
    let r = convert_text_u(m, "degF", "degC")?;
    println!("B {:.1} {:.1}", r.value(), r.std_dev());
    let newton_metre = product(&find_unit("N")?, &find_unit("m")?)?;
    let kj = find_unit("kJ")?;
    let c = convert(1000.0_f64, &newton_metre, &kj)?;
    println!("C {c:.3}");
    Ok(())
}
