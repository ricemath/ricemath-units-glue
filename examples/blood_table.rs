//! Rust-derived reference inputs and results for the native Blood replay.
use ricemath_units_glue::{
    Dimension, Error, Fraction, Unit, conversion, find_prefix, find_unit, rational,
};

type Failure = Box<dyn core::error::Error>;

fn dimension(s: &str) -> Result<Dimension, Failure> {
    let values = s
        .split(',')
        .map(str::parse)
        .collect::<Result<Vec<i32>, _>>()?;
    let [m, l, t, i, theta, n, j]: [i32; 7] = values.try_into().map_err(|_| "invalid dimension")?;
    Ok(Dimension::new(m, l, t, i, theta, n, j))
}
fn fraction(s: &str) -> Result<Fraction, Failure> {
    let (n, d) = s.split_once('/').ok_or("invalid fraction")?;
    Ok(Fraction::new(n.parse()?, d.parse()?).ok_or("invalid fraction")?)
}
fn dims(d: Dimension) -> String {
    d.exponents.map(|v| v.to_string()).join(",")
}
fn frac(f: Fraction) -> String {
    format!("{}/{}", f.numer(), f.denom())
}
fn unit(u: Unit) -> String {
    format!(
        "{};{};{};{};{:016x}",
        dims(u.dimension()),
        frac(u.factor()),
        u.pi(),
        frac(u.offset()),
        u.value().to_bits()
    )
}
fn error(e: Error) -> String {
    match e {
        Error::InvalidInput { name, reason } => format!("InvalidInput:{name}:{reason}"),
        Error::NoValue { reason } => format!("NoValue:{reason}"),
        Error::UnknownUnit { position } => format!("UnknownUnit:{position}"),
        Error::PrefixNotAllowed { position } => format!("PrefixNotAllowed:{position}"),
        _ => e.to_string(),
    }
}
fn result<T>(r: Result<T, Error>, encode: impl FnOnce(T) -> String) -> String {
    r.map_or_else(error, encode)
}
fn evaluate(name: &str, args: &str) -> Result<String, Failure> {
    let mut parts = args.split(';');
    let a = parts.next().unwrap_or_default();
    let b = parts.next().unwrap_or_default();
    let c = parts.next().unwrap_or_default();
    Ok(match name {
        "Unit.new" => result(Unit::new(dimension(a)?, fraction(b)?, c.parse()?), unit),
        "Unit.dimension" => result(find_unit(a), |u| dims(u.dimension())),
        "Unit.factor" => result(find_unit(a), |u| frac(u.factor())),
        "Unit.pi" => result(find_unit(a), |u| u.pi().to_string()),
        "Unit.offset" => result(find_unit(a), |u| frac(u.offset())),
        "Unit.value" => result(find_unit(a), |u| format!("{:016x}", u.value().to_bits())),
        "Unit.is_affine" => result(find_unit(a), |u| u.is_affine().to_string()),
        "Conversion.ratio" | "Conversion.pi" | "Conversion.zero" => {
            let map =
                find_unit(a).and_then(|from| find_unit(b).and_then(|to| conversion(&from, &to)));
            result(map, |v| match name {
                "Conversion.ratio" => frac(v.ratio()),
                "Conversion.pi" => v.pi().to_string(),
                _ => frac(v.zero()),
            })
        }
        "find_unit" => result(find_unit(a), unit),
        "find_prefix" => result(find_prefix(a), |p| {
            format!("{}|{}|{}", p.symbol, p.name, p.exponent)
        }),
        "unit.factor_value" => result(
            Unit::new(Dimension::DIMENSIONLESS, fraction(a)?, b.parse()?)
                .and_then(|u| ricemath_units_glue::factor_value::<f64>(&u)),
            |v| format!("{:016x}", v.to_bits()),
        ),
        "unit.factor_value_f32" => result(
            Unit::new(Dimension::DIMENSIONLESS, fraction(a)?, b.parse()?)
                .and_then(|u| ricemath_units_glue::factor_value::<f32>(&u)),
            |v| format!("{:08x}", v.to_bits()),
        ),
        "ldexp" => format!(
            "{:016x}",
            libm::ldexp(f64::from_bits(u64::from_str_radix(a, 16)?), b.parse()?).to_bits()
        ),
        "ldexp_f32" => format!(
            "{:08x}",
            libm::ldexpf(f32::from_bits(u32::from_str_radix(a, 16)?), b.parse()?).to_bits()
        ),
        "Dimension.new" => dims(dimension(a)?),
        "Dimension.is_dimensionless" => dimension(a)?.is_dimensionless().to_string(),
        "Dimension.mul" => result(dimension(a)?.mul(dimension(b)?), dims),
        "Dimension.div" => result(dimension(a)?.div(dimension(b)?), dims),
        "Dimension.powi" => result(dimension(a)?.powi(b.parse()?), dims),
        "Dimension.pow_ratio" => result(dimension(a)?.pow_ratio(b.parse()?, c.parse()?), dims),
        "new" => result(rational::new(a.parse()?, b.parse()?), frac),
        "from_int" => result(rational::from_int(a.parse()?), frac),
        "mul" => result(rational::mul(fraction(a)?, fraction(b)?), frac),
        "div" => result(rational::div(fraction(a)?, fraction(b)?), frac),
        "sub" => result(rational::sub(fraction(a)?, fraction(b)?), frac),
        "recip" => result(rational::recip(fraction(a)?), frac),
        "powi" => result(rational::powi(fraction(a)?, b.parse()?), frac),
        "raw" => frac(Fraction::new(a.parse()?, b.parse()?).unwrap_or(Fraction::ZERO)),
        "Fraction.to_float" => fraction(a)?
            .to_float::<f64>()
            .map_or_else(|| "None".into(), |v| format!("{:016x}", v.to_bits())),
        "Fraction.to_float_f32" => fraction(a)?
            .to_float::<f32>()
            .map_or_else(|| "None".into(), |v| format!("{:08x}", v.to_bits())),
        "Error.InvalidInput" => Error::InvalidInput {
            name: "q",
            reason: "must not be 0",
        }
        .to_string(),
        "Error.Syntax" => Error::Syntax {
            position: 3,
            reason: "expected a unit",
        }
        .to_string(),
        "Error.UnknownUnit" => Error::UnknownUnit { position: 0 }.to_string(),
        "Error.PrefixNotAllowed" => Error::PrefixNotAllowed { position: 1 }.to_string(),
        "Error.AffineInCompound" => Error::AffineInCompound { position: 2 }.to_string(),
        "Error.DimensionMismatch" => Error::DimensionMismatch {
            from: Dimension::LENGTH,
            to: Dimension::TIME,
        }
        .to_string(),
        "Error.NoValue" => Error::NoValue {
            reason: "an exact result does not fit in its integer type",
        }
        .to_string(),
        _ => return Err("unknown reference function".into()),
    })
}

// Only inputs live here. Results always come from the Rust API on this run.
type Cases = Vec<(&'static str, &'static str)>;

fn dimension_cases(out: &mut Cases) {
    for name in ["Dimension.new", "Dimension.is_dimensionless"] {
        for a in [
            "0,0,0,0,0,0,0",
            "1,2,3,4,5,6,7",
            "-2147483648,2147483647,0,0,0,0,0",
        ] {
            out.push((name, a));
        }
    }
    for name in ["Dimension.mul", "Dimension.div"] {
        for a in [
            "0,1,-1,0,0,0,0;0,0,1,0,0,0,0",
            "1,2,-2,0,0,0,0;0,0,1,0,0,0,0",
            "1,1,-2,0,0,0,0;0,2,0,0,0,0,0",
            "2147483647,0,0,0,0,0,0;1,0,0,0,0,0,0",
            "-2147483648,0,0,0,0,0,0;1,0,0,0,0,0,0",
        ] {
            out.push((name, a));
        }
    }
    for a in [
        "0,1,0,0,0,0,0;2",
        "0,1,0,0,0,0,0;3",
        "0,2,0,0,0,0,0;2147483647",
        "0,1,0,0,0,0,0;-2147483648",
        "0,0,0,0,0,0,0;0",
    ] {
        out.push(("Dimension.powi", a));
    }
    for a in [
        "0,2,0,0,0,0,0;1;2",
        "0,3,0,0,0,0,0;2;3",
        "0,2,0,0,0,0,0;-3;-2",
        "0,1,0,0,0,0,0;1;2",
        "0,1,0,0,0,0,0;1;0",
        "0,1,0,0,0,0,0;-2147483648;-1",
        "0,1,0,0,0,0,0;-2147483648;1",
        "0,1,0,0,0,0,0;2147483647;1",
        "0,2,0,0,0,0,0;2147483647;2",
        "1,2147483647,0,0,0,0,0;1;2",
        "2147483647,0,0,0,0,0,0;2;0",
    ] {
        out.push(("Dimension.pow_ratio", a));
    }
}

fn rational_cases(out: &mut Cases) {
    for a in [
        "6;-4",
        "0;-5",
        "1;0",
        "-170141183460469231731687303715884105728;0",
        "-170141183460469231731687303715884105728;-170141183460469231731687303715884105728",
        "170141183460469231731687303715884105727;-170141183460469231731687303715884105727",
        "-170141183460469231731687303715884105728;1",
    ] {
        out.push(("new", a));
    }
    for a in [
        "-7",
        "0",
        "170141183460469231731687303715884105727",
        "-170141183460469231731687303715884105728",
    ] {
        out.push(("from_int", a));
    }
    for name in ["mul", "div", "sub"] {
        for a in [
            "1/2;-2/3",
            "1/2;0/1",
            "170141183460469231731687303715884105727/1;2/1",
            "170141183460469231731687303715884105727/1;-1/1",
            "170141183460469231731687303715884105727/1;1/170141183460469231731687303715884105727",
        ] {
            out.push((name, a));
        }
    }
    for a in [
        "170141183460469231731687303715884105727/2;170141183460469231731687303715884105727/3",
        "1/3;170141183460469231731687303715884105727/2",
        "1/170141183460469231731687303715884105727;1/170141183460469231731687303715884105726",
        "-170141183460469231731687303715884105728/1;-170141183460469231731687303715884105728/1",
    ] {
        out.push(("sub", a));
    }
    for a in [
        "-2/3",
        "0/1",
        "1/170141183460469231731687303715884105727",
        "-170141183460469231731687303715884105728/1",
    ] {
        out.push(("recip", a));
    }
    for a in [
        "2/3;3",
        "2/3;-2",
        "-2/1;3",
        "5/7;0",
        "1/1;-2147483648",
        "2/1;126",
        "2/1;127",
        "0/1;-1",
        "0/1;0",
        "0/1;1",
        "10/1;38",
    ] {
        out.push(("powi", a));
    }
}

fn shared_cases(out: &mut Cases) {
    for a in [
        "6;-4",
        "1;0",
        "-170141183460469231731687303715884105728;1",
        "1;-170141183460469231731687303715884105728",
        "-170141183460469231731687303715884105728;-170141183460469231731687303715884105728",
    ] {
        out.push(("raw", a));
    }
    for name in ["Fraction.to_float", "Fraction.to_float_f32"] {
        for a in [
            "0/1",
            "-1/3",
            "1/2",
            "170141183460469231731687303715884105727/1",
            "1/170141183460469231731687303715884105727",
            "16777217/16777216",
            "9007199254740993/9007199254740992",
            "1/10",
            "-127/5000",
            "9007199254740993/1",
            "9007199254740995/1",
        ] {
            out.push((name, a));
        }
    }
    for name in [
        "Error.InvalidInput",
        "Error.Syntax",
        "Error.UnknownUnit",
        "Error.PrefixNotAllowed",
        "Error.AffineInCompound",
        "Error.DimensionMismatch",
        "Error.NoValue",
    ] {
        out.push((name, "-"));
    }
}

fn unit_cases(out: &mut Cases) {
    for a in [
        "0,1,0,0,0,0,0;127/5000;0",
        "0,0,0,0,0,0,0;1/1;1",
        "0,0,0,0,0,0,0;1/1;-4",
        "0,0,0,0,0,0,0;1/1;4",
        "0,1,0,0,0,0,0;0/1;5",
        "0,1,0,0,0,0,0;-1/1;0",
        "0,1,0,0,0,0,0;1/1;5",
        "0,0,0,0,0,0,0;1/1;-2147483648",
    ] {
        out.push(("Unit.new", a));
    }
    for name in [
        "Unit.dimension",
        "Unit.factor",
        "Unit.pi",
        "Unit.offset",
        "Unit.value",
        "Unit.is_affine",
    ] {
        for a in ["1", "in", "degC", "degF", "deg"] {
            out.push((name, a));
        }
    }
    for name in ["Conversion.ratio", "Conversion.pi", "Conversion.zero"] {
        for a in ["1;1", "deg;rad", "degF;degC"] {
            out.push((name, a));
        }
    }
    for name in ["unit.factor_value", "unit.factor_value_f32"] {
        for a in [
            "1/1;0",
            "1/1;1",
            "1/1;-4",
            "1/1;4",
            "127/5000;0",
            "1/1;-5",
            "1/1;5",
            "1/170141183460469231731687303715884105727;0",
            "1/170141183460469231731687303715884105727;-4",
            "170141183460469231731687303715884105727/1;4",
        ] {
            out.push((name, a));
        }
    }
    for a in [
        "3ff0000000000000;0",
        "3ff0000000000000;1024",
        "3ff0000000000000;-1074",
        "8000000000000000;2147483647",
        "3ff0000000000000;-2147483648",
        "0010000000000000;-1",
    ] {
        out.push(("ldexp", a));
    }
    for a in [
        "3f800000;0",
        "3f800000;128",
        "3f800000;-149",
        "80000000;2147483647",
        "3f800000;-2147483648",
        "00800000;-1",
    ] {
        out.push(("ldexp_f32", a));
    }
    for a in [
        "m",
        "kg",
        "g",
        "s",
        "A",
        "K",
        "mol",
        "cd",
        "rad",
        "sr",
        "Hz",
        "N",
        "Pa",
        "J",
        "W",
        "C",
        "V",
        "F",
        "ohm",
        "S",
        "Wb",
        "T",
        "H",
        "degC",
        "lm",
        "lx",
        "Bq",
        "Gy",
        "Sv",
        "kat",
        "L",
        "l",
        "bar",
        "min",
        "h",
        "d",
        "deg",
        "in",
        "ft",
        "mi",
        "lb",
        "lbm",
        "lbf",
        "psi",
        "atm",
        "torr",
        "Torr",
        "mmHg",
        "BTU_IT",
        "Btu",
        "cal_IT",
        "kWh",
        "hp",
        "gal",
        "degR",
        "degF",
        "delta_degC",
        "delta_degF",
        "km",
        "mm",
        "um",
        "µm",
        "nm",
        "dam",
        "hPa",
        "kPa",
        "MPa",
        "GPa",
        "mg",
        "Mg",
        "ms",
        "us",
        "µs",
        "kJ",
        "MJ",
        "kW",
        "MW",
        "mL",
        "ml",
        "dL",
        "mbar",
        "kbar",
        "mA",
        "kV",
        "mmol",
        "kmol",
        "Qm",
        "qm",
        "Ys",
        "ys",
        "mcd",
        "PPa",
        "PA",
        "mkat",
        "mGy",
        "Ts",
        "kHz",
        "MHz",
        "GHz",
        "mrad",
        "msr",
        "nF",
        "pF",
        "uH",
        "mT",
        "kN",
        "kohm",
        "Mohm",
        "mS",
        "mWb",
        "klm",
        "klx",
        "kBq",
        "mSv",
        "kK",
        "mK",
        "cg",
        "dg",
        "dag",
        "hg",
        "dPa",
        "das",
        "kft",
        "mkg",
        "kkg",
        "kdegC",
        "mdegF",
        "kmin",
        "kh",
        "kd",
        "mdeg",
        "kBtu",
        "MWh",
        "kpsi",
        "matm",
        "kin",
        "kdelta_degC",
        "xyz",
        "",
        "Km",
        "mmm",
        "µ",
        "da",
        "d_",
        "kilometre",
        "M",
        "KM",
        "Kg",
        "s_",
        "deg_",
        "BTU",
        "btu",
        "Degc",
        "kL_",
        "uµm",
        "no_unit",
        "k",
    ] {
        out.push(("find_unit", a));
    }
    for a in [
        "Q", "R", "Y", "Z", "E", "P", "T", "G", "M", "k", "h", "da", "d", "c", "m", "u", "µ", "n",
        "p", "f", "a", "z", "y", "r", "q", "K", "mm", "", "deka", "D", "U", "kk", "µm",
    ] {
        out.push(("find_prefix", a));
    }
}

fn cases() -> Cases {
    let mut out = Vec::new();
    dimension_cases(&mut out);
    rational_cases(&mut out);
    shared_cases(&mut out);
    unit_cases(&mut out);
    out
}
fn rows() -> Result<Vec<String>, Failure> {
    cases()
        .into_iter()
        .map(|(name, args)| Ok(format!("{name}\t{args}\t{}", evaluate(name, args)?)))
        .collect()
}
fn main() -> Result<(), Failure> {
    use std::io::Write;
    let stdout = std::io::stdout();
    let mut output = stdout.lock();
    for row in rows()? {
        writeln!(output, "{row}")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Failure, cases, rows};
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn reference_coverage_and_encoding() -> Result<(), Failure> {
        let rows = rows()?;
        let mut counts = BTreeMap::new();
        let mut identities = BTreeSet::new();
        for row in &rows {
            let fields: Vec<_> = row.split('\t').collect();
            let [name, args, value]: [&str; 3] =
                fields.try_into().map_err(|_| "invalid reference row")?;
            assert!(identities.insert((name, args)));
            *counts.entry(name).or_insert(0) += 1;
            let width = match name {
                "Fraction.to_float" | "Unit.value" | "unit.factor_value" | "ldexp" => 16,
                "Fraction.to_float_f32" | "unit.factor_value_f32" | "ldexp_f32" => 8,
                _ => 0,
            };
            if width > 0 && value != "None" && !value.contains(':') {
                assert_eq!(value.len(), width);
                assert!(value.bytes().all(|b| b.is_ascii_hexdigit()));
            }
        }
        assert_eq!(rows.len(), cases().len());
        assert_eq!(rows.len(), 380);
        assert_eq!(counts.len(), 39);
        for (name, count) in counts {
            assert!(
                count >= if name.starts_with("Error.") { 1 } else { 3 },
                "{name}"
            );
        }
        assert!(
            rows.iter()
                .any(|r| r.contains("InvalidInput:q:must not be 0"))
        );
        assert!(
            rows.iter()
                .any(|r| r.contains("InvalidInput:self:the power is not integral"))
        );
        assert!(
            rows.iter()
                .any(|r| r.contains("NoValue:an exact result does not fit"))
        );
        Ok(())
    }
}
