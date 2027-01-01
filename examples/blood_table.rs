//! Rust-derived reference inputs and results for the native Blood replay.
use ricemath_units_glue::{Dimension, Error, Fraction, rational};

fn dimension(s: &str) -> Dimension {
    let v: Vec<i32> = s.split(',').map(|x| x.parse().unwrap()).collect();
    Dimension::new(v[0], v[1], v[2], v[3], v[4], v[5], v[6])
}
fn fraction(s: &str) -> Fraction {
    let (n, d) = s.split_once('/').unwrap();
    Fraction::new(n.parse().unwrap(), d.parse().unwrap()).unwrap()
}
fn dims(d: Dimension) -> String {
    d.exponents.map(|v| v.to_string()).join(",")
}
fn frac(f: Fraction) -> String {
    format!("{}/{}", f.numer(), f.denom())
}
fn error(e: Error) -> String {
    match e {
        Error::InvalidInput { name, reason } => format!("InvalidInput:{name}:{reason}"),
        Error::NoValue { reason } => format!("NoValue:{reason}"),
        _ => e.to_string(),
    }
}
fn result<T>(r: Result<T, Error>, encode: impl FnOnce(T) -> String) -> String {
    r.map_or_else(error, encode)
}
fn evaluate(name: &str, args: &str) -> String {
    let a: Vec<&str> = args.split(';').collect();
    match name {
        "Dimension.new" => dims(dimension(a[0])),
        "Dimension.is_dimensionless" => dimension(a[0]).is_dimensionless().to_string(),
        "Dimension.mul" => result(dimension(a[0]).mul(dimension(a[1])), dims),
        "Dimension.div" => result(dimension(a[0]).div(dimension(a[1])), dims),
        "Dimension.powi" => result(dimension(a[0]).powi(a[1].parse().unwrap()), dims),
        "Dimension.pow_ratio" => result(dimension(a[0]).pow_ratio(a[1].parse().unwrap(), a[2].parse().unwrap()), dims),
        "new" => result(rational::new(a[0].parse().unwrap(), a[1].parse().unwrap()), frac),
        "from_int" => result(rational::from_int(a[0].parse().unwrap()), frac),
        "mul" => result(rational::mul(fraction(a[0]), fraction(a[1])), frac),
        "div" => result(rational::div(fraction(a[0]), fraction(a[1])), frac),
        "sub" => result(rational::sub(fraction(a[0]), fraction(a[1])), frac),
        "recip" => result(rational::recip(fraction(a[0])), frac),
        "powi" => result(rational::powi(fraction(a[0]), a[1].parse().unwrap()), frac),
        "raw" => frac(fraction(a[0])),
        "Fraction.to_float" => fraction(a[0]).to_float::<f64>().map_or_else(|| "None".into(), |v| format!("{:016x}", v.to_bits())),
        "Fraction.to_float_f32" => fraction(a[0]).to_float::<f32>().map_or_else(|| "None".into(), |v| format!("{:08x}", v.to_bits())),
        "Error.InvalidInput" => Error::InvalidInput { name: "q", reason: "must not be 0" }.to_string(),
        "Error.Syntax" => Error::Syntax { position: 3, reason: "expected a unit" }.to_string(),
        "Error.UnknownUnit" => Error::UnknownUnit { position: 0 }.to_string(),
        "Error.PrefixNotAllowed" => Error::PrefixNotAllowed { position: 1 }.to_string(),
        "Error.AffineInCompound" => Error::AffineInCompound { position: 2 }.to_string(),
        "Error.DimensionMismatch" => Error::DimensionMismatch { from: Dimension::LENGTH, to: Dimension::TIME }.to_string(),
        "Error.NoValue" => Error::NoValue { reason: "an exact result does not fit in its integer type" }.to_string(),
        _ => panic!("unknown reference function"),
    }
}

// Only inputs live here. Results always come from the Rust API on this run.
fn cases() -> Vec<(&'static str, &'static str)> {
    let mut out = Vec::new();
    for name in ["Dimension.new", "Dimension.is_dimensionless"] {
        for a in ["0,0,0,0,0,0,0", "1,2,3,4,5,6,7", "-2147483648,2147483647,0,0,0,0,0"] { out.push((name, a)); }
    }
    for name in ["Dimension.mul", "Dimension.div"] {
        for a in ["0,1,-1,0,0,0,0;0,0,1,0,0,0,0", "1,1,-2,0,0,0,0;0,2,0,0,0,0,0", "2147483647,0,0,0,0,0,0;1,0,0,0,0,0,0", "-2147483648,0,0,0,0,0,0;1,0,0,0,0,0,0"] { out.push((name, a)); }
    }
    for a in ["0,1,0,0,0,0,0;2", "0,1,0,0,0,0,0;3", "0,2,0,0,0,0,0;2147483647", "0,1,0,0,0,0,0;-2147483648", "0,0,0,0,0,0,0;0"] { out.push(("Dimension.powi", a)); }
    for a in ["0,2,0,0,0,0,0;1;2", "0,3,0,0,0,0,0;2;3", "0,2,0,0,0,0,0;-3;-2", "0,1,0,0,0,0,0;1;2", "0,1,0,0,0,0,0;1;0", "0,1,0,0,0,0,0;-2147483648;-1", "0,1,0,0,0,0,0;-2147483648;1", "0,1,0,0,0,0,0;2147483647;1", "0,2,0,0,0,0,0;2147483647;2", "1,2147483647,0,0,0,0,0;1;2", "2147483647,0,0,0,0,0,0;2;0"] { out.push(("Dimension.pow_ratio", a)); }
    for a in ["6;-4", "0;-5", "-170141183460469231731687303715884105728;0", "-170141183460469231731687303715884105728;-170141183460469231731687303715884105728", "170141183460469231731687303715884105727;-170141183460469231731687303715884105727", "-170141183460469231731687303715884105728;1"] { out.push(("new", a)); }
    for a in ["-7", "0", "170141183460469231731687303715884105727", "-170141183460469231731687303715884105728"] { out.push(("from_int", a)); }
    for name in ["mul", "div", "sub"] {
        for a in ["1/2;-2/3", "1/2;0/1", "170141183460469231731687303715884105727/1;2/1", "170141183460469231731687303715884105727/1;-1/1", "170141183460469231731687303715884105727/1;1/170141183460469231731687303715884105727"] { out.push((name, a)); }
    }
    for a in ["170141183460469231731687303715884105727/2;170141183460469231731687303715884105727/3", "1/3;170141183460469231731687303715884105727/2", "1/170141183460469231731687303715884105727;1/170141183460469231731687303715884105726", "-170141183460469231731687303715884105728/1;-170141183460469231731687303715884105728/1"] { out.push(("sub", a)); }
    for a in ["-2/3", "0/1", "1/170141183460469231731687303715884105727", "-170141183460469231731687303715884105728/1"] { out.push(("recip", a)); }
    for a in ["2/3;3", "2/3;-2", "-2/1;3", "5/7;0", "1/1;-2147483648", "2/1;126", "2/1;127", "0/1;-1", "0/1;0", "0/1;1", "10/1;38"] { out.push(("powi", a)); }
    for name in ["raw", "Fraction.to_float", "Fraction.to_float_f32"] {
        for a in ["0/1", "-1/3", "1/2", "170141183460469231731687303715884105727/1", "1/170141183460469231731687303715884105727", "16777217/16777216", "9007199254740993/9007199254740992"] { out.push((name, a)); }
    }
    for name in ["Error.InvalidInput", "Error.Syntax", "Error.UnknownUnit", "Error.PrefixNotAllowed", "Error.AffineInCompound", "Error.DimensionMismatch", "Error.NoValue"] { out.push((name, "-")); }
    out
}
fn rows() -> Vec<String> {
    cases().into_iter().map(|(name, args)| format!("{name}\t{args}\t{}", evaluate(name, args))).collect()
}
fn main() {
    for row in rows() { println!("{row}"); }
}

#[cfg(test)]
mod tests {
    use super::{cases, rows};
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn reference_coverage_and_encoding() {
        let rows = rows();
        let mut counts = BTreeMap::new();
        let mut identities = BTreeSet::new();
        for row in &rows {
            let fields: Vec<_> = row.split('\t').collect();
            assert_eq!(fields.len(), 3);
            assert!(identities.insert((fields[0], fields[1])));
            *counts.entry(fields[0]).or_insert(0) += 1;
            let width = match fields[0] { "Fraction.to_float" => 16, "Fraction.to_float_f32" => 8, _ => 0 };
            if width > 0 && fields[2] != "None" {
                assert_eq!(fields[2].len(), width);
                assert!(fields[2].bytes().all(|b| b.is_ascii_hexdigit()));
            }
        }
        assert_eq!(rows.len(), cases().len());
        assert_eq!(counts.len(), 23);
        for (name, count) in counts { assert!(count >= if name.starts_with("Error.") { 1 } else { 3 }, "{name}"); }
        assert!(rows.iter().any(|r| r.contains("InvalidInput:q:must not be 0")));
        assert!(rows.iter().any(|r| r.contains("InvalidInput:self:the power is not integral")));
        assert!(rows.iter().any(|r| r.contains("NoValue:an exact result does not fit")));
    }
}
