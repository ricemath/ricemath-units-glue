# Worked examples

Each example below shows one daily task, its numbers, the code and the printed result.

## Convert a line pressure from psi to pascals

A pipe carries 150 psi of water pressure. The control panel needs the value in pascals (Pa).

```rust
use ricemath_units_glue::convert_text;

fn main() -> Result<(), ricemath_units_glue::Error> {
    let pascal = convert_text(150.0_f64, "psi", "Pa")?;
    println!("150 psi = {pascal:.1} Pa");
    Ok(())
}
```

```python
import pyrmathunitsglue as glue

print(f"150 psi = {glue.convert_text(150.0, 'psi', 'Pa'):.1f} Pa")
```

```text
150 psi = 1034213.6 Pa
```

The panel can show the pressure in pascals, and the value is close to 1.03 MPa.

## Convert a tank temperature with its uncertainty

A sensor reads a tank at 68 degF. The sensor error is 1.8 degF, one standard deviation. The report needs degC with its uncertainty.

```rust
use ricemath_units_glue::Error;
use ricemath_units_glue::uncertain::{Measured, convert_text_u};

fn main() -> Result<(), Error> {
    let tank = Measured::new(68.0_f64, 1.8)?;
    let celsius = convert_text_u(tank, "degF", "degC")?;
    println!(
        "{:.1} degC, standard deviation {:.1} degC",
        celsius.value(),
        celsius.std_dev()
    );
    Ok(())
}
```

```python
import pyrmathunitsglue as glue

tank = glue.Measured(68.0, 1.8)
celsius = glue.convert_text(tank, "degF", "degC")
print(f"{celsius.nominal:.1f} degC, standard deviation {celsius.std_dev:.1f} degC")
```

```text
20.0 degC, standard deviation 1.0 degC
```

The tank is at 20.0 degC, and the sensor error is 1.0 degC after the conversion.

## Find the work of a push in kilojoules

A worker pushes a box with a force of 250 N over a distance of 4 m. The work in newton metres (N m) is 1000 N m. The report needs kilojoules (kJ).

```rust
use ricemath_units_glue::{convert, find_unit, product};

fn main() -> Result<(), ricemath_units_glue::Error> {
    let newton_metre = product(&find_unit("N")?, &find_unit("m")?)?;
    let kilojoule = find_unit("kJ")?;
    let kilojoules = convert(1000.0_f64, &newton_metre, &kilojoule)?;
    println!("1000 N m = {kilojoules:.3} kJ");
    Ok(())
}
```

```python
import pyrmathunitsglue as glue

newton_metre = glue.product(glue.find_unit("N"), glue.find_unit("m"))
kilojoule = glue.find_unit("kJ")
print(f"1000 N m = {glue.convert(1000.0, newton_metre, kilojoule):.3f} kJ")
```

```text
1000 N m = 1.000 kJ
```

The push does 1.000 kJ of work, so the report can use the kilojoule value directly.
