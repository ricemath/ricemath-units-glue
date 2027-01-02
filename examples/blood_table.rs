//! Rust-derived reference inputs and results for the native Blood replay.
use ricemath_units_glue::batch::{convert_slice, converter};
use ricemath_units_glue::bulk::{CallError, call_batch, call_batch_f32, status_code};
use ricemath_units_glue::parse::{convert_text, parse_unit};
use ricemath_units_glue::signature::{arguments, find_argument};
use ricemath_units_glue::whole_task::convert_table;
use ricemath_units_glue::{
    Converter, Dimension, Error, Fraction, Unit, conversion, factor_value, find_prefix, find_unit,
    power, product, quotient, rational, root,
};
use ricemath_units_glue::{Role, check_argument, convert, convert_exact, format_base, symbol_of};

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
        Error::DimensionMismatch { .. } => "DimensionMismatch".into(),
        Error::UnknownUnit { position } => format!("UnknownUnit:{position}"),
        Error::PrefixNotAllowed { position } => format!("PrefixNotAllowed:{position}"),
        Error::Syntax { position, reason } => format!("Syntax:{position}:{reason}"),
        Error::AffineInCompound { position } => format!("AffineInCompound:{position}"),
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
        _ => return evaluate_unit(name, args),
    })
}

fn algebra_unit(spec: &str) -> Result<Unit, Failure> {
    if let Some(parts) = spec.strip_prefix('@') {
        let fields: Vec<_> = parts.split(':').collect();
        let [d, f, pi]: [&str; 3] = fields.try_into().map_err(|_| "invalid unit parts")?;
        return Ok(Unit::new(dimension(d)?, fraction(f)?, pi.parse()?)?);
    }
    let mut out = Unit::ONE;
    for item in spec.split_whitespace() {
        let (symbol, k) = item.split_once('^').unwrap_or((item, "1"));
        let symbol = symbol.replace('|', "");
        let u = if symbol == "1" {
            Unit::ONE
        } else {
            find_unit(&symbol)?
        };
        // A standalone affine unit must reach the function under test unchanged.
        if spec == item && k == "1" {
            return Ok(u);
        }
        out = product(&out, &power(&u, k.parse()?)?)?;
    }
    Ok(out)
}
fn evaluate_algebra(name: &str, args: &str) -> Result<String, Failure> {
    let (a, b) = args.split_once(';').unwrap_or((args, ""));
    let a = algebra_unit(a)?;
    Ok(match name {
        "product" => result(product(&a, &algebra_unit(b)?), unit),
        "quotient" => result(quotient(&a, &algebra_unit(b)?), unit),
        "power" => result(power(&a, b.parse()?), unit),
        "root" => result(root(&a, b.parse()?), unit),
        "factor_value" => result(factor_value::<f64>(&a), |v| format!("{:016x}", v.to_bits())),
        "factor_value_f32" => result(factor_value::<f32>(&a), |v| format!("{:08x}", v.to_bits())),
        "conversion" => result(conversion(&a, &algebra_unit(b)?), |c| {
            format!("{};{};{}", frac(c.ratio()), c.pi(), frac(c.zero()))
        }),
        _ => return Err("unknown algebra function".into()),
    })
}

fn evaluate_unit(name: &str, args: &str) -> Result<String, Failure> {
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
                .and_then(|u| factor_value::<f64>(&u)),
            |v| format!("{:016x}", v.to_bits()),
        ),
        "unit.factor_value_f32" => result(
            Unit::new(Dimension::DIMENSIONLESS, fraction(a)?, b.parse()?)
                .and_then(|u| factor_value::<f32>(&u)),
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
        _ => return evaluate_glue(name, args),
    })
}

fn role(r: Role) -> &'static str {
    match r {
        Role::Input => "input",
        Role::Output => "output",
    }
}
fn bits64(s: &str) -> Result<f64, Failure> {
    Ok(f64::from_bits(u64::from_str_radix(s, 16)?))
}
fn bits32(s: &str) -> Result<f32, Failure> {
    Ok(f32::from_bits(u32::from_str_radix(s, 16)?))
}
fn table<T: ricemath_units_glue::Float>(
    a: &str,
    b: &str,
    c: &str,
    args: &str,
    bits: fn(&str) -> Result<T, Failure>,
    hex: fn(T) -> String,
) -> Result<String, Failure> {
    let parts: Vec<&str> = args.split(';').collect();
    let [_, _, _, out_len, errors_len]: [&str; 5] =
        parts.try_into().map_err(|_| "invalid table arguments")?;
    let list = |s: &str| -> Vec<String> {
        if s.is_empty() {
            Vec::new()
        } else {
            s.split(',').map(str::to_owned).collect()
        }
    };
    let values = list(a)
        .iter()
        .map(|s| bits(s))
        .collect::<Result<Vec<T>, _>>()?;
    let texts = list(b);
    let units: Vec<&str> = texts.iter().map(String::as_str).collect();
    let mut out = vec![T::ZERO; out_len.parse()?];
    let mut errors = vec![Some(Error::NoValue { reason: "unset" }); errors_len.parse()?];
    Ok(
        match convert_table(&values, &units, c, &mut out, &mut errors) {
            Err(e) => error(e),
            Ok(s) => {
                let first = s.first_failed.map_or("-".to_owned(), |i| i.to_string());
                let outs: Vec<String> = out.iter().map(|v| hex(*v)).collect();
                let errs: Vec<String> = errors
                    .iter()
                    .map(|e| e.map_or("-".to_owned(), error))
                    .collect();
                format!(
                    "{}|{}|{first}|{}|{}|{}",
                    s.converted,
                    s.failed,
                    dims(s.dimension),
                    outs.join(","),
                    errs.join(",")
                )
            }
        },
    )
}
fn batch_converter<T: ricemath_units_glue::Float>(
    args: &str,
    _bits: fn(&str) -> Result<T, Failure>,
    hex: fn(T) -> String,
) -> Result<String, Failure> {
    let (a, b) = args.split_once(';').ok_or("invalid converter arguments")?;
    Ok(result(
        converter::<T>(&algebra_unit(a)?, &algebra_unit(b)?),
        |c| format!("{},{}", hex(c.ratio()), hex(c.zero())),
    ))
}
fn batch_part<T: ricemath_units_glue::Float>(
    args: &str,
    part: fn(&Converter<T>) -> T,
    hex: fn(T) -> String,
) -> Result<String, Failure> {
    let (a, b) = args.split_once(';').ok_or("invalid converter arguments")?;
    Ok(result(
        converter::<T>(&algebra_unit(a)?, &algebra_unit(b)?),
        |c| hex(part(&c)),
    ))
}
fn batch_apply<T: ricemath_units_glue::Float>(
    a: &str,
    b: &str,
    c: &str,
    bits: fn(&str) -> Result<T, Failure>,
    hex: fn(T) -> String,
) -> Result<String, Failure> {
    let value = bits(a)?;
    let map = converter::<T>(&algebra_unit(b)?, &algebra_unit(c)?);
    Ok(result(map.and_then(|m| m.apply(value)), hex))
}
fn batch_slice<T: ricemath_units_glue::Float>(
    a: &str,
    b: &str,
    c: &str,
    bits: fn(&str) -> Result<T, Failure>,
    hex: fn(T) -> String,
) -> Result<String, Failure> {
    let mut values = if a.is_empty() {
        Vec::new()
    } else {
        a.split(',').map(bits).collect::<Result<Vec<T>, _>>()?
    };
    Ok(result(
        convert_slice(&mut values, &algebra_unit(b)?, &algebra_unit(c)?),
        |()| values.iter().map(|v| hex(*v)).collect::<Vec<_>>().join(","),
    ))
}
type BulkRun<T> = fn(u32, &[&[T]], &mut [&mut [T]], &mut [i32]) -> Result<(), CallError>;
fn bulk_call<T: ricemath_units_glue::Float>(
    args: &str,
    bits: fn(&str) -> Result<T, Failure>,
    hex: fn(T) -> String,
    run: BulkRun<T>,
) -> Result<String, Failure> {
    let parts: Vec<&str> = args.split(';').collect();
    let [id, columns, outs, rows, out_len] = parts[..] else {
        return Err("invalid bulk arguments".into());
    };
    let inputs = if columns == "-" {
        Vec::new()
    } else {
        columns
            .split('|')
            .map(|c| {
                if c.is_empty() {
                    Ok(Vec::new())
                } else {
                    c.split(',').map(bits).collect::<Result<Vec<T>, _>>()
                }
            })
            .collect::<Result<Vec<Vec<T>>, _>>()?
    };
    let mut outputs = vec![vec![T::ZERO; out_len.parse()?]; outs.parse()?];
    let mut status = vec![-1_i32; rows.parse()?];
    let input_refs: Vec<&[T]> = inputs.iter().map(Vec::as_slice).collect();
    let mut output_refs: Vec<&mut [T]> = outputs.iter_mut().map(Vec::as_mut_slice).collect();
    if let Err(e) = run(id.parse()?, &input_refs, &mut output_refs, &mut status) {
        return Ok(format!("CallError:{e:?}"));
    }
    let codes: Vec<String> = status.iter().map(i32::to_string).collect();
    let mut text = codes.join(",");
    for column in &outputs {
        let cells: Vec<String> = column.iter().map(|v| hex(*v)).collect();
        text.push('|');
        text.push_str(&cells.join(","));
    }
    Ok(text)
}
fn evaluate_bulk(name: &str, args: &str) -> Result<String, Failure> {
    Ok(match name {
        "call_batch" => bulk_call::<f64>(
            args,
            bits64,
            |v| format!("{:016x}", v.to_bits()),
            call_batch,
        )?,
        "call_batch_f32" => bulk_call::<f32>(
            args,
            bits32,
            |v| format!("{:08x}", v.to_bits()),
            call_batch_f32,
        )?,
        "status_code" => {
            let error = match args {
                "InvalidInput" => Error::InvalidInput {
                    name: "x",
                    reason: "y",
                },
                "Syntax" => Error::Syntax {
                    position: 0,
                    reason: "y",
                },
                "UnknownUnit" => Error::UnknownUnit { position: 0 },
                "PrefixNotAllowed" => Error::PrefixNotAllowed { position: 0 },
                "AffineInCompound" => Error::AffineInCompound { position: 0 },
                "DimensionMismatch" => Error::DimensionMismatch {
                    from: Dimension::new(0, 0, 0, 0, 0, 0, 0),
                    to: Dimension::new(0, 0, 0, 0, 0, 0, 0),
                },
                "NoValue" => Error::NoValue { reason: "y" },
                _ => return Err("unknown error name".into()),
            };
            status_code(&error).to_string()
        }
        _ => return evaluate_batch(name, args),
    })
}
fn evaluate_batch(name: &str, args: &str) -> Result<String, Failure> {
    let mut parts = args.split(';');
    let a = parts.next().unwrap_or_default();
    let b = parts.next().unwrap_or_default();
    let c = parts.next().unwrap_or_default();
    Ok(match name {
        "converter" => batch_converter::<f64>(args, bits64, |v| format!("{:016x}", v.to_bits()))?,
        "converter_f32" => {
            batch_converter::<f32>(args, bits32, |v| format!("{:08x}", v.to_bits()))?
        }
        "Converter.ratio" => {
            batch_part::<f64>(args, Converter::ratio, |v| format!("{:016x}", v.to_bits()))?
        }
        "Converter.zero" => {
            batch_part::<f64>(args, Converter::zero, |v| format!("{:016x}", v.to_bits()))?
        }
        "Converter.ratio_f32" => {
            batch_part::<f32>(args, Converter::ratio, |v| format!("{:08x}", v.to_bits()))?
        }
        "Converter.zero_f32" => {
            batch_part::<f32>(args, Converter::zero, |v| format!("{:08x}", v.to_bits()))?
        }
        "Converter.apply" => {
            batch_apply::<f64>(a, b, c, bits64, |v| format!("{:016x}", v.to_bits()))?
        }
        "Converter.apply_f32" => {
            batch_apply::<f32>(a, b, c, bits32, |v| format!("{:08x}", v.to_bits()))?
        }
        "convert_slice" => {
            batch_slice::<f64>(a, b, c, bits64, |v| format!("{:016x}", v.to_bits()))?
        }
        "convert_slice_f32" => {
            batch_slice::<f32>(a, b, c, bits32, |v| format!("{:08x}", v.to_bits()))?
        }
        _ => return evaluate_algebra(name, args),
    })
}
fn evaluate_glue(name: &str, args: &str) -> Result<String, Failure> {
    let mut parts = args.split(';');
    let a = parts.next().unwrap_or_default();
    let b = parts.next().unwrap_or_default();
    let c = parts.next().unwrap_or_default();
    let key: Vec<&str> = a.split(',').collect();
    Ok(match name {
        "format_base" => {
            let mut buf = vec![0_u8; b.parse()?];
            result(
                format_base(dimension(a)?, &mut buf).map(str::to_owned),
                |s| s,
            )
        }
        "parse_unit" => result(parse_unit(args), unit),
        "convert_text" => result(convert_text::<f64>(bits64(a)?, b, c), |v| {
            format!("{:016x}", v.to_bits())
        }),
        "convert_text_f32" => result(convert_text::<f32>(bits32(a)?, b, c), |v| {
            format!("{:08x}", v.to_bits())
        }),
        "symbol_of" => result(symbol_of(&algebra_unit(a)?), str::to_owned),
        "convert" => result(
            convert::<f64>(bits64(a)?, &algebra_unit(b)?, &algebra_unit(c)?),
            |v| format!("{:016x}", v.to_bits()),
        ),
        "convert_f32" => result(
            convert::<f32>(bits32(a)?, &algebra_unit(b)?, &algebra_unit(c)?),
            |v| format!("{:08x}", v.to_bits()),
        ),
        "convert_exact" => result(
            convert_exact(fraction(a)?, &algebra_unit(b)?, &algebra_unit(c)?),
            frac,
        ),
        "convert_table" => {
            table::<f64>(a, b, c, args, bits64, |v| format!("{:016x}", v.to_bits()))?
        }
        "convert_table_f32" => {
            table::<f32>(a, b, c, args, bits32, |v| format!("{:08x}", v.to_bits()))?
        }
        "arguments" => {
            let [k, f, v]: [&str; 3] = key.try_into().map_err(|_| "invalid argument key")?;
            result(arguments(k, f, v), |rows| {
                let items: Vec<String> = rows
                    .iter()
                    .map(|r| format!("{}:{}", r.name, role(r.role)))
                    .collect();
                format!("{}|{}", rows.len(), items.join(","))
            })
        }
        "find_argument" => {
            let [k, f, v, n]: [&str; 4] = key.try_into().map_err(|_| "invalid argument key")?;
            result(find_argument(k, f, v, n), |r| {
                format!(
                    "{}|{}|{}|{};{};{};{}",
                    role(r.role),
                    r.stated,
                    r.expression,
                    dims(r.unit.dimension()),
                    frac(r.unit.factor()),
                    r.unit.pi(),
                    frac(r.unit.offset())
                )
            })
        }
        "check_argument" => {
            let [k, f, v, n, u]: [&str; 5] = key.try_into().map_err(|_| "invalid argument key")?;
            let row = find_argument(k, f, v, n);
            result(
                row.and_then(|r| {
                    check_argument(
                        r,
                        &algebra_unit(u).map_err(|_| Error::NoValue { reason: "bad unit" })?,
                    )
                }),
                |c| format!("{};{};{}", frac(c.ratio()), c.pi(), frac(c.zero())),
            )
        }
        _ => return evaluate_bulk(name, args),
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

const FIND_UNIT_CASES: &[&str] = &[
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
];
const FIND_PREFIX_CASES: &[&str] = &[
    "Q", "R", "Y", "Z", "E", "P", "T", "G", "M", "k", "h", "da", "d", "c", "m", "u", "µ", "n", "p",
    "f", "a", "z", "y", "r", "q", "K", "mm", "", "deka", "D", "U", "kk", "µm",
];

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
        for a in ["m", "in", "degC", "degF", "deg"] {
            out.push((name, a));
        }
    }
    for name in ["Conversion.ratio", "Conversion.pi", "Conversion.zero"] {
        for a in ["m;m", "deg;rad", "degF;degC"] {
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
    for &a in FIND_UNIT_CASES {
        out.push(("find_unit", a));
    }
    for &a in FIND_PREFIX_CASES {
        out.push(("find_prefix", a));
    }
}

// Algebra fixture inputs; only the inputs are stored here.
const PRODUCT_INPUTS: &[&str] = &[
    "lbf;in^-2",
    "kg;m s^-2",
    "N;m",
    "W;s",
    "J;s^-1",
    "BTU_IT;h^-1 ft^-2 delta_degF^-1",
    "k|m;h^-1",
    "deg;deg",
    "deg^3;deg",
    "deg^3;deg^2",
    "Q|m;Y|m",
    "q|m;y|m",
    "degC;m",
    "m;degF",
    "m^2147483647;m",
    "gal;min^-1",
    "lb;ft^-3",
    "ohm;S",
    "V;A",
    "Wb;m^-2",
    "cd;sr",
    "mol;s^-1",
    "Pa;s",
    "rad;m",
    "degC;degF",
    "@0,0,0,0,0,0,0:1/1:4;deg",
];
const QUOTIENT_INPUTS: &[&str] = &[
    "lbf;in^-2",
    "kg;m s^-2",
    "N;m",
    "W;s",
    "J;s^-1",
    "BTU_IT;h^-1 ft^-2 delta_degF^-1",
    "k|m;h^-1",
    "deg;deg",
    "deg^3;deg",
    "deg^3;deg^2",
    "Q|m;Y|m",
    "q|m;y|m",
    "degC;m",
    "m;degF",
    "m^2147483647;m",
    "gal;min^-1",
    "lb;ft^-3",
    "ohm;S",
    "V;A",
    "Wb;m^-2",
    "cd;sr",
    "mol;s^-1",
    "Pa;s",
    "rad;m",
    "m^-2147483648;m",
    "deg^-4;deg",
    "degC;degF",
];
const POWER_INPUTS: &[&str] = &[
    "in;-2",
    "ft;3",
    "deg;4",
    "deg;5",
    "deg;-4",
    "m;0",
    "Q|m;2",
    "Q|m;1",
    "degF;2",
    "degC;1",
    "mi;-1",
    "L;-3",
    "g;12",
    "g;13",
    "m^1000000000;3",
    "psi;2",
    "BTU_IT;-1",
    "k|W h;1",
    "u|s;-2",
    "lbf;7",
    "lbf;8",
    "degC;0",
    "1;-2147483648",
    "m;-2147483648",
    "deg;2147483647",
];
const ROOT_INPUTS: &[&str] = &[
    "m^2;2",
    "ft^2;2",
    "ft;2",
    "in^3;3",
    "L;3",
    "m;0",
    "m;-1",
    "degC;2",
    "deg^2;2",
    "deg;2",
    "gal;3",
    "m^-4;4",
    "k|m^2;2",
    "psi^2;2",
    "m;1",
    "h^2;2",
    "c|m^6;3",
    "k|g^2 m^-6;2",
    "1;2147483647",
    "degC;0",
    "@0,0,0,0,0,0,0:2/1:0;2",
    "@0,0,0,0,0,0,0:1/2:0;2",
];
const CONVERSION_INPUTS: &[&str] = &[
    "degF;degC",
    "degC;degF",
    "K;degC",
    "degC;K",
    "degF;K",
    "K;degF",
    "degR;degF",
    "degF;degR",
    "atm;torr",
    "psi;k|Pa",
    "deg;rad",
    "rad;deg",
    "m;s",
    "degC;delta_degC",
    "degC;K deg",
    "Q|m;q|m",
    "mi;ft",
    "BTU_IT;cal_IT",
    "kWh;BTU_IT",
    "hp;W",
    "gal;in^3",
    "deg^2;sr",
    "degC;degC",
    "@0,1,0,0,0,0,0:170141183460469231731687303715884105727/1:0;qm",
];
const FACTOR_VALUE_INPUTS: &[&str] = &[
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
    "Q|m",
    "R|m",
    "Y|m",
    "Z|m",
    "E|m",
    "P|m",
    "T|m",
    "G|m",
    "M|m",
    "k|m",
    "h|m",
    "da|m",
    "d|m",
    "c|m",
    "m|m",
    "u|m",
    "µ|m",
    "n|m",
    "p|m",
    "f|m",
    "a|m",
    "z|m",
    "y|m",
    "r|m",
    "q|m",
    "deg^2",
    "deg^-1",
    "deg^-4",
    "deg^3 m",
    "lbf in^-2",
    "BTU_IT h^-1 ft^-2 delta_degF^-1",
    "n|m^4 c|m",
    "q|g",
    "q|m q|g^-1",
    "Q|m^1 k|g",
    "gal min^-1",
    "mi h^-1",
    "k|m h^-1",
    "ft^3 lb^-1",
    "lb ft^-3",
    "@0,0,0,0,0,0,0:1/170141183460469231731687303715884105727:-4",
];
const FACTOR_VALUE_F32_INPUTS: &[&str] = &[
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
    "Q|m",
    "R|m",
    "Y|m",
    "Z|m",
    "E|m",
    "P|m",
    "T|m",
    "G|m",
    "M|m",
    "k|m",
    "h|m",
    "da|m",
    "d|m",
    "c|m",
    "m|m",
    "u|m",
    "µ|m",
    "n|m",
    "p|m",
    "f|m",
    "a|m",
    "z|m",
    "y|m",
    "r|m",
    "q|m",
    "deg^2",
    "deg^-1",
    "deg^-4",
    "deg^3 m",
    "lbf in^-2",
    "BTU_IT h^-1 ft^-2 delta_degF^-1",
    "n|m^4 c|m",
    "q|g",
    "q|m q|g^-1",
    "Q|m^1 k|g",
    "gal min^-1",
    "mi h^-1",
    "k|m h^-1",
    "ft^3 lb^-1",
    "lb ft^-3",
    "@0,0,0,0,0,0,0:170141183460469231731687303715884105727/1:4",
    "@0,0,0,0,0,0,0:1/170141183460469231731687303715884105727:-4",
];

fn algebra_cases(out: &mut Cases) {
    for &args in PRODUCT_INPUTS {
        out.push(("product", args));
    }
    for &args in QUOTIENT_INPUTS {
        out.push(("quotient", args));
    }
    for &args in POWER_INPUTS {
        out.push(("power", args));
    }
    for &args in ROOT_INPUTS {
        out.push(("root", args));
    }
    for &args in CONVERSION_INPUTS {
        out.push(("conversion", args));
    }
    for &args in FACTOR_VALUE_INPUTS {
        out.push(("factor_value", args));
    }
    for &args in FACTOR_VALUE_F32_INPUTS {
        out.push(("factor_value_f32", args));
    }
}

const FORMAT_BASE_INPUTS: &[&str] = &[
    "1,-1,-2,0,0,0,0;32",
    "0,1,0,0,0,0,0;1",
    "1,1,-2,0,0,0,0;9",
    "0,0,0,0,0,0,0;1",
    "1,1,1,1,1,1,1;32",
    "0,-2147483648,0,0,0,0,0;32",
    "0,2147483647,0,0,0,0,0;32",
    "0,0,0,0,0,0,0;0",
    "0,1,0,0,0,0,0;0",
    "1,1,-2,0,0,0,0;8",
    "0,-1,0,0,0,0,0;2",
    "0,-1,0,0,0,0,0;3",
    "0,0,2,0,0,0,0;3",
];
const SYMBOL_OF_INPUTS: &[&str] = &[
    "m",
    "kg",
    "sr",
    "L",
    "l",
    "lb",
    "lbm",
    "BTU_IT",
    "Btu",
    "Pa",
    "degC",
    "degF",
    "k|m",
    "m s^-1",
    "BTU_IT h^-1",
];
const CONVERT_INPUTS: &[&str] = &[
    "3ff0000000000000;m;ft",
    "0000000000000000;m;ft",
    "c004000000000000;m;ft",
    "3fb999999999999a;ft;m",
    "4040000000000000;degF;degC",
    "4071126666666666;K;degC",
    "7ff8000000000000;m;ft",
    "7ff0000000000000;m;ft",
    "fff0000000000000;ft;m",
    "7fefffffffffffff;m;ft",
    "3ff0000000000000;m;s",
    "7ff8000000000000;m;s",
    "3ff0000000000000;deg;rad",
    "4056800000000000;deg;rad",
    "0000000000000001;m;ft",
    "4000000000000000;degC;K",
];
const CONVERT_F32_INPUTS: &[&str] = &[
    "3f800000;m;ft",
    "00000000;m;ft",
    "c0200000;m;ft",
    "3dcccccd;ft;m",
    "42000000;degF;degC",
    "43889333;K;degC",
    "7fc00000;m;ft",
    "7f800000;m;ft",
    "7f7fffff;m;ft",
    "3f800000;m;s",
    "42b40000;deg;rad",
    "00000001;m;ft",
];
const CONVERT_EXACT_INPUTS: &[&str] = &[
    "32/1;degF;degC",
    "0/1;degC;degF",
    "-40/1;degC;degF",
    "27315/100;K;degC",
    "1/1;m;ft",
    "1/3;ft;m",
    "1/1;m;s",
    "1/1;deg;rad",
    "0/1;deg;rad",
    "170141183460469231731687303715884105727/1;m;ft",
];
const ARGUMENTS_INPUTS: &[&str] = &[
    "ricemath-psychro,calc_from_rel_hum,ip",
    "ricemath-psychro,calc_from_t_dew_point,si",
    "ricemath-psychro,dry_air_density,si",
    "ricemath-psychro,degree_of_saturation,ip",
    "nope,calc_from_rel_hum,ip",
    "nope,nope,nope",
    "ricemath-psychro,nope,ip",
    "ricemath-psychro,calc_from_rel_hum,nope",
];
const FIND_ARGUMENT_INPUTS: &[&str] = &[
    "ricemath-psychro,calc_from_rel_hum,ip,t_dry_bulb",
    "ricemath-psychro,calc_from_rel_hum,ip,rel_hum",
    "ricemath-psychro,calc_from_rel_hum,ip,pressure",
    "ricemath-psychro,calc_from_rel_hum,ip,hum_ratio",
    "ricemath-psychro,calc_from_rel_hum,ip,nope",
    "ricemath-psychro,calc_from_rel_hum,nope,t_dry_bulb",
    "ricemath-psychro,nope,ip,t_dry_bulb",
    "nope,calc_from_rel_hum,ip,t_dry_bulb",
];
const CHECK_ARGUMENT_INPUTS: &[&str] = &[
    "ricemath-psychro,calc_from_rel_hum,ip,t_dry_bulb,degC",
    "ricemath-psychro,calc_from_rel_hum,ip,t_dry_bulb,K",
    "ricemath-psychro,calc_from_rel_hum,ip,t_dry_bulb,degF",
    "ricemath-psychro,calc_from_rel_hum,ip,rel_hum,1",
    "ricemath-psychro,calc_from_rel_hum,ip,pressure,Pa",
    "ricemath-psychro,calc_from_rel_hum,ip,t_dry_bulb,m",
    "ricemath-psychro,calc_from_rel_hum,ip,nope,m",
];

const PARSE_UNIT_INPUTS: &[&str] = &[
    "kg*m/s^2",
    "W/(m^2*K)",
    "lbf/in^2",
    "BTU_IT/(h*ft^2*degF)",
    "BTU_IT/(h*ft^2*delta_degF)",
    "degC",
    " degC ",
    "degF",
    "(degC)",
    "degC^1",
    "degC*m",
    "m*degC",
    "K",
    "degR",
    "delta_degC",
    "kg * m / s ^ 2",
    "  kg*m/s^2  ",
    "m/s*s",
    "m/(s*s)",
    "m/s/s",
    "1",
    "1/s",
    "1^2",
    "(1)",
    "m^-2",
    "m^+2",
    "m^ -2",
    "m ^2",
    "m^(2)",
    "m^- 2",
    "m^99",
    "m^100",
    "m^-99",
    "m^-100",
    "m^007",
    "m^2^3",
    "m2",
    "m^",
    "m^-",
    "",
    "   ",
    "*",
    "m*",
    "m/",
    "*m",
    "(m",
    "m)",
    "()",
    "((((((((m))))))))",
    "(((((((((m)))))))))",
    "((((((((m)))))))) ",
    "m m",
    "m**2",
    "m·s",
    "m;s",
    "km/h",
    "mi/h",
    "ft/s^2",
    "gal/min",
    "L/s",
    "kWh",
    "k|m",
    "kft",
    "mkg",
    "xyz*m",
    "m*xyz",
    "m/(xyz)",
    "Qm^5",
    "Qm*Qm",
    "deg^4",
    "deg^5",
    "deg*deg*deg*deg*deg",
    "(deg^2)^2",
    "(deg^3)^2",
    "psi*in^2",
    "lbf/ft^2*ft^2",
    "µm",
    "um",
    "J/(kg*K)",
    "Btu/lb",
    "ft^3/lb",
    "lb/ft^3",
    "kg/kg",
    "lb/lb",
    "m^3/kg",
    "W/(m*K)",
    "BTU_IT/(h*ft*delta_degF)",
    "kat/mol",
    "cd*sr",
    "lm/m^2",
    "V*A",
    "ohm*A^2",
    "Wb/m^2",
    "H/ohm",
    "F*V",
    "C/s",
    "mmHg",
    "torr/atm",
    "cal_IT/(g*delta_degC)",
    "hp/W",
    "rad/deg",
    "1/1",
    "m/1",
    "1*1",
    "(m^2)^2",
    "((m/s)^2/(kg^-1))",
    "s^-1*Hz^-1",
    "N*m/J",
    "x^2",
    "_",
    "dam",
    "mµ",
    "m^-0",
    "degR*m",
    "(m)^2",
    "m /s",
    "m* s",
    "m^+",
    "((((((((m)))))))",
    "(m))",
    "1m",
    "µ",
    "kg·m",
];
const CONVERT_TEXT_INPUTS: &[&str] = &[
    "3ff0000000000000;psi;Pa",
    "4004000000000000;kg*m/s^2;lbf",
    "4059000000000000;degC;degF",
    "3ff0000000000000;W/(m^2*K);BTU_IT/(h*ft^2*delta_degF)",
    "3ff0000000000000;BTU_IT/(h*ft^2*degF);W/(m^2*K)",
    "3ff0000000000000;m;fff",
    "3ff0000000000000;m;kft",
    "7ff8000000000000;m;ft",
    "3ff0000000000000;m;s",
    "3ff0000000000000;km/h;m/s",
    "404e000000000000;mi/h;km/h",
    "3ff0000000000000;kWh;BTU_IT",
    "3ff0000000000000;gal/min;L/s",
    "4066800000000000;deg;rad",
    "402d666666666666;psi;atm",
    "3ff0000000000000;mmHg;torr",
    "3ff0000000000000;(;m",
    "3ff0000000000000;m;m^",
    "4040000000000000;degF;degC",
    "c044000000000000; degF;degC ",
    "4042800000000000;degC;(degF)",
    "3ff0000000000000;J/(kg*K);Btu/(lb*delta_degR)",
    "3ff0000000000000;J/(kg*K);Btu/(lb*degR)",
    "7e37e43c8800759c;m;ft",
    "7fee42d130773b76;m;ft",
    "4014000000000000;µm;nm",
    "3ff0000000000000;ft^3/lb;m^3/kg",
    "3fd0000000000000;deg^2;sr",
    "7ff0000000000000;m;ft",
    "bff8000000000000;degC;K",
];
const CONVERT_TEXT_F32_INPUTS: &[&str] = &[
    "3f800000;psi;Pa",
    "40200000;kg*m/s^2;lbf",
    "42c80000;degC;degF",
    "3f800000;W/(m^2*K);BTU_IT/(h*ft^2*delta_degF)",
    "3f800000;BTU_IT/(h*ft^2*degF);W/(m^2*K)",
    "3f800000;m;fff",
    "3f800000;m;kft",
    "7fc00000;m;ft",
    "3f800000;m;s",
    "3f800000;km/h;m/s",
    "42700000;mi/h;km/h",
    "3f800000;kWh;BTU_IT",
    "3f800000;gal/min;L/s",
    "43340000;deg;rad",
    "416b3333;psi;atm",
    "3f800000;mmHg;torr",
    "3f800000;(;m",
    "3f800000;m;m^",
    "42000000;degF;degC",
    "c2200000; degF;degC ",
    "42140000;degC;(degF)",
    "3f800000;J/(kg*K);Btu/(lb*delta_degR)",
    "3f800000;J/(kg*K);Btu/(lb*degR)",
    "7f800000;m;ft",
    "40a00000;µm;nm",
    "3f800000;ft^3/lb;m^3/kg",
    "3e800000;deg^2;sr",
    "7f61b1e6;m;ft",
    "bfc00000;degC;K",
];

const CONVERT_TABLE_INPUTS: &[&str] = &[
    "4028000000000000,4008000000000000,406f400000000000;in,ft,cm;m;3;3",
    "3ff0000000000000,3ff0000000000000,3ff0000000000000;m,m,m;m;3;3",
    "4040000000000000,4059000000000000;degF,degC;K;2;2",
    "3ff0000000000000,7ff8000000000000,3ff0000000000000;m,m,s;ft;3;3",
    "3ff0000000000000,3ff0000000000000;m,(;ft;2;2",
    "7ff8000000000000;(;ft;1;1",
    "7fe0000000000000,3ff0000000000000;m,m;ft;2;2",
    "7ff0000000000000;m;ft;1;1",
    ";;m;0;0",
    "3ff0000000000000,3ff0000000000000;m;ft;2;2",
    "3ff0000000000000;m;ft;0;1",
    "3ff0000000000000;m;ft;1;0",
    "3ff0000000000000;m;(;1;1",
    "3ff0000000000000;m,m;(;1;1",
    "3ff0000000000000;m;(;0;0",
];
const CONVERT_TABLE_F32_INPUTS: &[&str] = &[
    "41400000,40400000,437a0000;in,ft,cm;m;3;3",
    "3f800000,3f800000,3f800000;m,m,m;m;3;3",
    "42000000,42c80000;degF,degC;K;2;2",
    "3f800000,7fc00000,3f800000;m,m,s;ft;3;3",
    "3f800000,3f800000;m,(;ft;2;2",
    "7fc00000;(;ft;1;1",
    "7f000000,3f800000;m,m;ft;2;2",
    "7f800000;m;ft;1;1",
    ";;m;0;0",
    "3f800000,3f800000;m;ft;2;2",
    "3f800000;m;ft;0;1",
    "3f800000;m;ft;1;0",
    "3f800000;m;(;1;1",
    "3f800000;m,m;(;1;1",
    "3f800000;m;(;0;0",
];

const CONVERTER_INPUTS: &[&str] = &["m;ft", "ft;m", "degF;K", "degC;degF", "m;s", "deg;rad"];
const CONVERTER_F32_INPUTS: &[&str] = CONVERTER_INPUTS;
const CONVERTER_PART_INPUTS: &[&str] = &["m;ft", "degF;K", "m;s", "deg;rad"];
const APPLY_INPUTS: &[&str] = &[
    "3ff0000000000000;m;ft",
    "0000000000000000;m;ft",
    "c004000000000000;ft;m",
    "4059000000000000;degF;K",
    "7fefffffffffffff;m;ft",
    "7ff8000000000000;m;ft",
    "7ff0000000000000;m;ft",
    "3ff0000000000000;m;s",
];
const APPLY_F32_INPUTS: &[&str] = &[
    "3f800000;m;ft",
    "00000000;m;ft",
    "c0200000;ft;m",
    "42c80000;degF;K",
    "7f7fffff;m;ft",
    "7fc00000;m;ft",
    "7f800000;m;ft",
    "3f800000;m;s",
];
const SLICE_INPUTS: &[&str] = &[
    "3ff0000000000000,c004000000000000,0000000000000000;m;ft",
    "3fb999999999999a,7e37e43c8800759c;ft;m",
    "4059000000000000,0000000000000000;degF;K",
    ";m;ft",
    ";m;s",
    "3ff0000000000000,7ff8000000000000;m;ft",
    "3ff0000000000000,7ff0000000000000;m;s",
    "3ff0000000000000,7fefffffffffffff;m;ft",
    "3ff0000000000000;m;s",
];
const SLICE_F32_INPUTS: &[&str] = &[
    "3f800000,c0200000,00000000;m;ft",
    "3dcccccd,7149f2ca;ft;m",
    "42c80000,00000000;degF;K",
    ";m;ft",
    ";m;s",
    "3f800000,7fc00000;m;ft",
    "3f800000,7f800000;m;s",
    "3f800000,7f7fffff;m;ft",
    "3f800000;m;s",
];

const BULK_INPUTS: &[&str] = &[
    "2;0000000000000000,3ff0000000000000;1;2;2",
    "2;3ff0000000000000;1;3;3",
    "2;404d000000000000,bff0000000000000,7ff8000000000000,3ff8000000000000,404c800000000000;1;5;5",
    "0;4059000000000000,7ff8000000000000,4059000000000000,4059000000000000|3ff0000000000000,0000000000000000,0000000000000000,0000000000000000|4000000000000000,0000000000000000,0000000000000000,4008000000000000;1;4;4",
    "0;7fefffffffffffff|3ff0000000000000|4000000000000000;1;1;1",
    "0;4059000000000000|404d000000000000|0000000000000000;1;1;1",
    "0;7ff0000000000000,4059000000000000|0000000000000000|0000000000000000;1;2;2",
    "9;-;1;1;1",
    "2;0000000000000000|0000000000000000;1;1;1",
    "2;0000000000000000;2;1;1",
    "2;0000000000000000,3ff0000000000000;1;3;3",
    "2;0000000000000000;1;2;1",
    "2;-;1;1;1",
    "2;;1;0;0",
];
const BULK_F32_INPUTS: &[&str] = &[
    "2;00000000,3f800000;1;2;2",
    "2;3f800000;1;3;3",
    "2;42680000,bf800000,7fc00000,3fc00000,42640000;1;5;5",
    "0;42c80000,7fc00000,42c80000,42c80000|3f800000,00000000,00000000,00000000|40000000,00000000,00000000,40400000;1;4;4",
    "0;7f7fffff|3f800000|40000000;1;1;1",
    "0;7f800000,42c80000|00000000|00000000;1;2;2",
    "9;-;1;1;1",
    "2;00000000|00000000;1;1;1",
    "2;00000000;2;1;1",
    "2;00000000,3f800000;1;3;3",
];
const STATUS_INPUTS: &[&str] = &[
    "InvalidInput",
    "Syntax",
    "UnknownUnit",
    "PrefixNotAllowed",
    "AffineInCompound",
    "DimensionMismatch",
    "NoValue",
];

fn glue_cases(out: &mut Cases) {
    for (name, inputs) in [
        ("format_base", FORMAT_BASE_INPUTS),
        ("symbol_of", SYMBOL_OF_INPUTS),
        ("convert", CONVERT_INPUTS),
        ("convert_f32", CONVERT_F32_INPUTS),
        ("convert_exact", CONVERT_EXACT_INPUTS),
        ("parse_unit", PARSE_UNIT_INPUTS),
        ("convert_text", CONVERT_TEXT_INPUTS),
        ("convert_text_f32", CONVERT_TEXT_F32_INPUTS),
        ("convert_table", CONVERT_TABLE_INPUTS),
        ("convert_table_f32", CONVERT_TABLE_F32_INPUTS),
        ("converter", CONVERTER_INPUTS),
        ("converter_f32", CONVERTER_F32_INPUTS),
        ("Converter.ratio", CONVERTER_PART_INPUTS),
        ("Converter.zero", CONVERTER_PART_INPUTS),
        ("Converter.ratio_f32", CONVERTER_PART_INPUTS),
        ("Converter.zero_f32", CONVERTER_PART_INPUTS),
        ("Converter.apply", APPLY_INPUTS),
        ("Converter.apply_f32", APPLY_F32_INPUTS),
        ("convert_slice", SLICE_INPUTS),
        ("convert_slice_f32", SLICE_F32_INPUTS),
        ("call_batch", BULK_INPUTS),
        ("call_batch_f32", BULK_F32_INPUTS),
        ("status_code", STATUS_INPUTS),
        ("arguments", ARGUMENTS_INPUTS),
        ("find_argument", FIND_ARGUMENT_INPUTS),
        ("check_argument", CHECK_ARGUMENT_INPUTS),
    ] {
        for &args in inputs {
            out.push((name, args));
        }
    }
}

fn cases() -> Cases {
    let mut out = Vec::new();
    dimension_cases(&mut out);
    rational_cases(&mut out);
    shared_cases(&mut out);
    unit_cases(&mut out);
    algebra_cases(&mut out);
    glue_cases(&mut out);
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
                "Converter.ratio" | "Converter.zero" | "Converter.apply" | "factor_value"
                | "Fraction.to_float" | "Unit.value" | "unit.factor_value" | "ldexp" => 16,
                "Converter.ratio_f32"
                | "Converter.zero_f32"
                | "Converter.apply_f32"
                | "factor_value_f32"
                | "Fraction.to_float_f32"
                | "unit.factor_value_f32"
                | "ldexp_f32" => 8,
                _ => 0,
            };
            if width > 0 && value != "None" && value != "DimensionMismatch" && !value.contains(':')
            {
                assert_eq!(value.len(), width);
                assert!(value.bytes().all(|b| b.is_ascii_hexdigit()));
            }
        }
        assert_eq!(rows.len(), cases().len());
        assert_eq!(rows.len(), 1097);
        assert_eq!(counts.len(), 72);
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
