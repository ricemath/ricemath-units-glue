//! SVERIF checks: the fresh oracle points of `tests/sverif/generated/fresh_points.tsv` (route O,
//! made by `tools/sverif/fresh_points.py`) and the edge cases and properties of `docs/sverif/dod.md`.

mod common;

use common::{Out, unit_of};
use ricemath_units_glue::algebra::factor_value;
use ricemath_units_glue::batch::{convert_slice, converter};
use ricemath_units_glue::convert::convert;
use ricemath_units_glue::{Error, Float};

struct Point {
    function: String,
    value: f64,
    from: String,
    to: String,
    o: f64,
    scale: f64,
    k: f64,
    x: Option<f64>,
}

fn points() -> Vec<Point> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let num = |s: &str| s.parse::<f64>().unwrap_or(f64::NAN);
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("exact:"))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 8, "bad row {l:?}");
            Point {
                function: f[0].to_string(),
                value: num(f[1]),
                from: f[2].to_string(),
                to: f[3].to_string(),
                o: num(f[4]),
                scale: num(f[5]),
                k: num(f[6]),
                x: (f[7] != "-").then(|| num(f[7])),
            }
        })
        .collect()
}

fn bound<T: Float>(p: &Point) -> f64 {
    p.k * (T::EPSILON.to_f64() * p.scale + T::MIN_POSITIVE.to_f64())
}

fn check<T: Float>(name: &str) {
    let mut n = 0;
    for p in points().iter().filter(|p| p.function == name) {
        n += 1;
        let (a, b) = (unit_of(&p.from), unit_of(&p.to));
        let v = T::from_f64(p.value);
        let y1 = convert(v, &a, &b).unwrap().to_f64();
        let y2 = converter::<T>(&a, &b).unwrap().apply(v).unwrap().to_f64();
        let mut s = [v];
        convert_slice(&mut s, &a, &b).unwrap();
        let y3 = s[0].to_f64();
        let y4 = convert_text(v, &p.from, &p.to).unwrap().to_f64();
        for y in [y2, y3, y4] {
            assert_eq!(y.to_bits(), y1.to_bits());
        }
        for y in [y1, y2, y3, y4] {
            let x = p.x.unwrap();
            assert!((y - x).abs() <= bound::<T>(p) + (x - p.o).abs());
            assert!(
                (y - p.o).abs() <= bound::<T>(p),
                "{name} {} {}->{}: got {y:e}, oracle {:e}",
                p.value,
                p.from,
                p.to,
                p.o
            );
        }
    }
    assert!(n >= 5, "{name}: only {n} fresh rows");
}

#[test]
fn fresh_convert_f64() {
    check::<f64>("convert");
}

#[test]
fn fresh_convert_f32() {
    check::<f32>("convert_f32");
}

#[test]
fn fresh_factor_value() {
    let mut n = 0;
    for p in points().iter().filter(|p| p.function == "factor_value") {
        n += 1;
        let u = unit_of(&p.from);
        let y = factor_value::<f64>(&u).unwrap();
        assert!(
            (y - p.o).abs() <= bound::<f64>(p),
            "{}: got {y:e}, oracle {:e}",
            p.from,
            p.o
        );
        let x = p.x.unwrap();
        assert!((y - x).abs() <= bound::<f64>(p) + (x - p.o).abs());
        let y32 = factor_value::<f32>(&u).unwrap().to_f64();
        assert!((y32 - x).abs() <= bound::<f32>(p) + (x - p.o).abs());
        assert!(
            (y32 - p.o).abs() <= bound::<f32>(p),
            "{} f32: got {y32:e}, oracle {:e}",
            p.from,
            p.o
        );
    }
    assert_eq!(n, 4);
}

#[test]
fn common_replay_still_passes() {
    let r = common::replay::<f64, _>("factor_value", |_, s| {
        factor_value::<f64>(&unit_of(s)).map(Out::Value)
    });
    assert_eq!(r.counts().0, 98);
}

#[test]
fn invalid_value_and_mismatch_codes() {
    let (m, ft, kg) = (unit_of("m"), unit_of("ft"), unit_of("kg"));
    for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            common::code(&convert(v, &m, &ft).unwrap_err()),
            "InvalidInput:value"
        );
    }
    assert_eq!(
        common::code(&convert(1.0, &m, &kg).unwrap_err()),
        "DimensionMismatch"
    );
    assert!(matches!(
        convert(1.0e308, &m, &ft),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn zero_points_are_exact() {
    let r = convert(32.0, &unit_of("degF"), &unit_of("degC")).unwrap();
    assert_eq!(r, 0.0);
    let k = convert(0.0, &unit_of("degC"), &unit_of("K")).unwrap();
    assert!((k - 273.15).abs() <= 4.0 * f64::EPSILON * 273.15);
}

#[test]
fn round_trip_within_bound() {
    let (m, ft) = (unit_of("m"), unit_of("ft"));
    for v in [7.3, -183.77, 1e-30, 2.5e300] {
        let back = convert(convert(v, &m, &ft).unwrap(), &ft, &m).unwrap();
        assert!(
            (back - v).abs() <= 16.0 * f64::EPSILON * v.abs(),
            "{v}: {back}"
        );
    }
}

// ---- Statements of docs/sverif/dod.md that SVERIF 2 left SKIPPED (fix 1). Values are definitions. ----

use ricemath_units_glue::{
    ARGUMENTS, BASE_COUNT, Dimension, PREFIXES, Rational, UNITS, arguments, check_argument,
    conversion, convert_exact, convert_text, find_argument, find_prefix, find_unit, format_base,
    parse_unit, power, product, quotient, root, symbol_of,
};

fn kind(e: &Error) -> &'static str {
    match e {
        Error::InvalidInput { .. } => "InvalidInput",
        Error::Syntax { .. } => "Syntax",
        Error::UnknownUnit { .. } => "UnknownUnit",
        Error::PrefixNotAllowed { .. } => "PrefixNotAllowed",
        Error::AffineInCompound { .. } => "AffineInCompound",
        Error::DimensionMismatch { .. } => "DimensionMismatch",
        Error::NoValue { .. } => "NoValue",
        _ => "Other",
    }
}

#[test]
fn d1_1_dimension_const_ops() {
    const A: Dimension = Dimension::new(1, 2, -3, 0, 0, 0, 0);
    const B: Dimension = Dimension::new(0, 1, 0, 0, 0, 0, 0);
    const P: Result<Dimension, Error> = A.mul(B);
    const Q: Result<Dimension, Error> = A.div(B);
    const W: Result<Dimension, Error> = B.powi(3);
    const R: Result<Dimension, Error> = Dimension::new(0, 4, 0, 0, 0, 0, 0).pow_ratio(1, 2);
    assert_eq!(P.unwrap(), Dimension::new(1, 3, -3, 0, 0, 0, 0));
    assert_eq!(Q.unwrap(), Dimension::new(1, 1, -3, 0, 0, 0, 0));
    assert_eq!(W.unwrap(), Dimension::new(0, 3, 0, 0, 0, 0, 0));
    assert_eq!(R.unwrap(), Dimension::new(0, 2, 0, 0, 0, 0, 0));
    assert_eq!(BASE_COUNT, 7);
    assert!(Dimension::new(0, 0, 0, 0, 0, 0, 0).is_dimensionless());
    let big = Dimension::new(i32::MAX, 0, 0, 0, 0, 0, 0);
    assert!(matches!(big.powi(2), Err(Error::NoValue { .. })));
}

#[test]
fn d1_2_rational_both_floats() {
    let r = Rational::new(6, -4).unwrap();
    assert_eq!((r.numer(), r.denom()), (-3, 2));
    assert_eq!(r.to_float::<f64>(), Some(-1.5));
    assert_eq!(r.to_float::<f32>(), Some(-1.5f32));
    assert!(Rational::new(1, 0).is_err());
    assert!(
        Rational::new(i128::MAX, 1)
            .unwrap()
            .checked_mul(Rational::from_int(2).unwrap())
            .is_err()
    );
}

#[test]
fn d1_4_table_counts() {
    assert_eq!(UNITS.len(), 58);
    assert_eq!(PREFIXES.len(), 25);
    assert_eq!(ARGUMENTS.len(), 314);
}

#[test]
fn d2_1_product_quotient_exact() {
    let (m, s, ft) = (unit_of("m"), unit_of("s"), unit_of("ft"));
    let p = product(&m, &s).unwrap();
    assert_eq!(p.dimension(), Dimension::new(0, 1, 1, 0, 0, 0, 0));
    assert_eq!(p.factor(), Rational::from_int(1).unwrap());
    let q = quotient(&ft, &s).unwrap();
    assert_eq!(q.dimension(), Dimension::new(0, 1, -1, 0, 0, 0, 0));
    assert_eq!(q.factor(), ft.factor());
    assert_eq!(product(&m, &s).unwrap(), product(&s, &m).unwrap());
    let (d, r) = (unit_of("deg"), unit_of("rad"));
    assert_eq!(product(&d, &d).unwrap().pi(), 2 * d.pi());
    assert_eq!(quotient(&d, &r).unwrap().pi(), d.pi());
}

#[test]
fn d2_2_power_root_exact() {
    let ft = unit_of("ft");
    let c = power(&ft, 3).unwrap();
    assert_eq!(c.factor(), ft.factor().checked_powi(3).unwrap());
    assert_eq!(c.dimension(), Dimension::new(0, 3, 0, 0, 0, 0, 0));
    assert_eq!(root(&c, 3).unwrap(), ft);
    assert_eq!(
        power(&ft, -2).unwrap().dimension(),
        Dimension::new(0, -2, 0, 0, 0, 0, 0)
    );
    assert_eq!(kind(&root(&ft, 0).unwrap_err()), "InvalidInput");
    assert_eq!(kind(&root(&ft, 2).unwrap_err()), "InvalidInput");
}

#[test]
fn d2_4_conversion_fields_exact() {
    let (ft, m) = (unit_of("ft"), unit_of("m"));
    let c = conversion(&ft, &m).unwrap();
    assert_eq!(c.ratio(), ft.factor().checked_div(m.factor()).unwrap());
    assert_eq!(c.pi(), 0);
    assert!(c.zero().is_zero());
    let (f, k) = (unit_of("degF"), unit_of("K"));
    let c = conversion(&f, &k).unwrap();
    let want = k
        .offset()
        .checked_mul(k.factor())
        .unwrap()
        .checked_div(f.factor())
        .unwrap()
        .checked_sub(f.offset())
        .unwrap();
    assert_eq!(c.zero(), want);
}

#[test]
fn d2_7_convert_exact() {
    let r = convert_exact(
        Rational::from_int(32).unwrap(),
        &unit_of("degF"),
        &unit_of("degC"),
    )
    .unwrap();
    assert!(r.is_zero());
    let r = convert_exact(
        Rational::from_int(1).unwrap(),
        &unit_of("ft"),
        &unit_of("m"),
    )
    .unwrap();
    assert_eq!(r, unit_of("ft").factor());
    let e = convert_exact(
        Rational::from_int(1).unwrap(),
        &unit_of("deg"),
        &unit_of("rad"),
    );
    assert!(e.is_err());
}

#[test]
fn d2_9_lookup_prefix() {
    let km = find_unit("km").unwrap();
    assert_eq!(km.factor(), Rational::from_int(1000).unwrap());
    let min = find_unit("min").unwrap();
    assert_eq!(min.factor(), Rational::from_int(60).unwrap());
    assert!(find_prefix("k").is_ok());
    assert!(find_prefix("zzz").is_err());
}

#[test]
fn d2_10_d2_11_format_symbol() {
    let mut buf = [0u8; 64];
    let d = Dimension::new(1, 2, -3, 0, 0, 0, 0);
    assert_eq!(format_base(d, &mut buf).unwrap(), "kg*m^2*s^-3");
    assert_eq!(
        format_base(Dimension::new(0, 1, 0, 0, 0, 0, 0), &mut buf).unwrap(),
        "m"
    );
    assert_eq!(
        format_base(Dimension::new(0, 0, 0, 0, 0, 0, 0), &mut buf).unwrap(),
        "1"
    );
    assert!(format_base(d, &mut [0u8; 3]).is_err());
    assert!(format_base(d, &mut []).is_err());
    assert_eq!(symbol_of(&unit_of("m")).unwrap(), "m");
}

#[test]
fn d2_12_parse_and_text() {
    let a = parse_unit("m/s^2").unwrap();
    let b = quotient(&unit_of("m"), &power(&unit_of("s"), 2).unwrap()).unwrap();
    assert_eq!(a, b);
    let y = convert_text(1.0f64, "ft", "m").unwrap();
    assert_eq!(y, convert(1.0f64, &unit_of("ft"), &unit_of("m")).unwrap());
    let y = convert_text(1.0f32, "ft", "m").unwrap();
    assert_eq!(y, convert(1.0f32, &unit_of("ft"), &unit_of("m")).unwrap());
}

#[test]
fn d2_13_signature_rows() {
    let a = &ARGUMENTS[0];
    assert!(
        arguments(a.krate, a.function, a.variant)
            .unwrap()
            .iter()
            .any(|x| x.name == a.name)
    );
    assert!(find_argument(a.krate, a.function, a.variant, a.name).is_ok());
    assert_eq!(
        kind(&arguments("nope", a.function, a.variant).unwrap_err()),
        "InvalidInput"
    );
    let _ = check_argument;
}

#[test]
fn d3_error_variants_reachable() {
    let seen = [
        convert(f64::NAN, &unit_of("m"), &unit_of("ft")).unwrap_err(),
        parse_unit("m/").unwrap_err(),
        parse_unit("xyz").unwrap_err(),
        parse_unit("kft").unwrap_err(),
        parse_unit("m*degC").unwrap_err(),
        convert(1.0, &unit_of("m"), &unit_of("kg")).unwrap_err(),
        convert(1.0e308, &unit_of("m"), &unit_of("ft")).unwrap_err(),
    ];
    let names: Vec<&str> = seen.iter().map(kind).collect();
    assert_eq!(
        names,
        [
            "InvalidInput",
            "Syntax",
            "UnknownUnit",
            "PrefixNotAllowed",
            "AffineInCompound",
            "DimensionMismatch",
            "NoValue"
        ]
    );
}

#[test]
fn d3_affine_and_byte_positions() {
    let (c, m) = (unit_of("degC"), unit_of("m"));
    assert_eq!(kind(&product(&c, &m).unwrap_err()), "InvalidInput");
    assert_eq!(kind(&power(&c, 2).unwrap_err()), "InvalidInput");
    assert!(matches!(
        parse_unit("m*xyz"),
        Err(Error::UnknownUnit { position: 2 })
    ));
    // micro sign is two bytes in UTF-8
    assert!(matches!(
        parse_unit("\u{b5}m*xyz"),
        Err(Error::UnknownUnit { position: 4 })
    ));
    assert!(matches!(
        parse_unit("m*degC"),
        Err(Error::AffineInCompound { position: 2 })
    ));
}

// Given the previously skipped edge domains, all public float paths check the same inputs.
fn recheck_float_edges<T: Float>() {
    let m = unit_of("m");
    for v in [T::ZERO, -T::ZERO, T::MIN_POSITIVE, T::MAX, -T::MAX] {
        let c = converter::<T>(&m, &m).unwrap();
        let mut values = [v];
        convert_slice(&mut values, &m, &m).unwrap();
        for y in [
            convert(v, &m, &m).unwrap(),
            c.apply(v).unwrap(),
            values[0],
            convert_text(v, "m", "m").unwrap(),
        ] {
            assert_eq!(y.to_f64().to_bits(), v.to_f64().to_bits());
        }
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let v = T::from_f64(bad);
        for e in [
            convert(v, &m, &m).unwrap_err(),
            converter::<T>(&m, &m).unwrap().apply(v).unwrap_err(),
            convert_text(v, "m", "m").unwrap_err(),
        ] {
            assert!(matches!(e, Error::InvalidInput { name: "value", .. }));
        }
        for i in 0..3 {
            let mut values = [T::ONE; 3];
            values[i] = v;
            let before = values.map(|x| x.to_f64().to_bits());
            assert!(matches!(
                convert_slice(&mut values, &m, &m),
                Err(Error::InvalidInput { name: "values", .. })
            ));
            assert_eq!(values.map(|x| x.to_f64().to_bits()), before);
        }
    }
}

#[test]
fn recheck_float_edges_both_types() {
    recheck_float_edges::<f64>();
    recheck_float_edges::<f32>();
}

#[test]
fn recheck_subnormal_identity_neighbors() {
    // Given IEEE boundary neighbors, identity conversion preserves every bit through every path.
    for v in [
        f64::from_bits(1),
        f64::from_bits(f64::MIN_POSITIVE.to_bits() - 1),
        f64::from_bits(f64::MIN_POSITIVE.to_bits() + 1),
    ] {
        let m = unit_of("m");
        for v in [v, -v] {
            let mut values = [v];
            convert_slice(&mut values, &m, &m).unwrap();
            for y in [
                convert(v, &m, &m).unwrap(),
                converter::<f64>(&m, &m).unwrap().apply(v).unwrap(),
                values[0],
                convert_text(v, "m", "m").unwrap(),
            ] {
                assert_eq!(y.to_bits(), v.to_bits());
            }
        }
    }
    for v in [
        f32::from_bits(1),
        f32::from_bits(f32::MIN_POSITIVE.to_bits() - 1),
        f32::from_bits(f32::MIN_POSITIVE.to_bits() + 1),
    ] {
        let m = unit_of("m");
        for v in [v, -v] {
            let mut values = [v];
            convert_slice(&mut values, &m, &m).unwrap();
            for y in [
                convert(v, &m, &m).unwrap(),
                converter::<f32>(&m, &m).unwrap().apply(v).unwrap(),
                values[0],
                convert_text(v, "m", "m").unwrap(),
            ] {
                assert_eq!(y.to_bits(), v.to_bits());
            }
        }
    }
}

#[test]
fn recheck_every_permitted_prefix() {
    // Given every permitted table/prefix pair, lookup agrees with exact decimal multiplication.
    for row in UNITS.iter().filter(|r| r.prefixable) {
        for prefix in &PREFIXES {
            let symbol = format!("{}{}", prefix.symbol, row.symbol);
            if let Some(exact) = UNITS.iter().find(|r| r.symbol == symbol) {
                assert_eq!(find_unit(&symbol), Ok(exact.unit));
                continue;
            }
            let scale = Rational::from_int(10)
                .unwrap()
                .checked_powi(prefix.exponent)
                .unwrap();
            let actual = find_unit(&symbol).unwrap();
            assert_eq!(actual.dimension(), row.unit.dimension());
            assert_eq!(
                actual.factor(),
                row.unit.factor().checked_mul(scale).unwrap()
            );
            assert_eq!(actual.pi(), row.unit.pi());
            assert!(actual.offset().is_zero());
            assert_eq!(find_prefix(prefix.symbol), Ok(prefix));
        }
    }
}

#[test]
fn recheck_report_and_followup_contract() {
    // Given the DOD inventory, the report must retain each statement and concrete evidence.
    let report = include_str!("../docs/sverif/report.md");
    for line in include_str!("../docs/sverif/dod.md")
        .lines()
        .filter(|l| l.starts_with("| D"))
    {
        let id = line.split('|').nth(1).unwrap().trim();
        let prefix = format!("| {id} |");
        let rows: Vec<_> = report.lines().filter(|l| l.starts_with(&prefix)).collect();
        assert_eq!(rows.len(), 1, "{id}");
        let fields: Vec<_> = rows[0].split('|').collect();
        assert!(["yes", "no", "SKIPPED"].contains(&fields[2].trim()));
        assert_ne!(fields[3].trim(), "");
    }
    let marker: Vec<_> = report.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(marker.len(), 4);
    assert_eq!(marker[0], "SVERIF:");
    assert!(["A", "B", "C", "D", "F"].contains(&marker[1]));
    assert_eq!(marker[2].len(), 10);
    assert_eq!(marker[3].len(), 40);
    assert!(marker[3].bytes().all(|b| b.is_ascii_hexdigit()));
    check_followup_contract(marker[1]);
    check_text_source_audit(report);
}

fn check_followup_contract(grade: &str) {
    let followups = include_str!("../docs/sverif/followups.md");
    if grade == "A" {
        assert_eq!(followups, "No follow-up rows: grade A.\n");
    } else {
        let blocks: Vec<_> = followups.trim().split("\n\n").collect();
        assert!((1..=6).contains(&blocks.len()));
        for (i, block) in blocks.iter().enumerate() {
            assert!(block.starts_with(&format!("KEY_TAIL: SVERIF-FIX-R2-{}-", i + 1)));
            assert!(block.contains("\nSIZE: m\nDEPENDS_ON: none\nTEXT:"));
            assert!(block.contains("\nFiles it may change: "));
            let (text, criteria) = block.split_once("\nCRITERIA:\n").unwrap();
            assert!(text.ends_with(
                "Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`."
            ));
            assert!((2..=6).contains(&criteria.lines().count()));
            for criterion in criteria.lines() {
                assert!(
                    criterion.contains("Given ")
                        && criterion.contains(", when ")
                        && criterion.contains(", then ")
                );
            }
        }
    }
}

#[test]
fn text_exponent_and_nesting_boundaries() {
    for exponent in ["99", "+99", "-99", "00099", "+00099", "-00099"] {
        assert_eq!(parse_unit(&format!("1^{exponent}")).unwrap(), unit_of("1"));
    }
    for exponent in ["100", "+100", "-100", "000100", "+000100", "-000100"] {
        assert!(matches!(
            parse_unit(&format!(" 1 ^ {exponent}")),
            Err(Error::Syntax { position: 5, .. })
        ));
    }
    let eight = format!("{}1{}", "(".repeat(8), ")".repeat(8));
    assert_eq!(parse_unit(&eight).unwrap(), unit_of("1"));
    let nine = format!(" {}1{}", "(".repeat(9), ")".repeat(9));
    assert!(matches!(
        parse_unit(&nine),
        Err(Error::Syntax { position: 9, .. })
    ));
}

#[test]
fn text_malformed_grammar_positions() {
    // One fresh case per parser grammar failure rule; positions count UTF-8 bytes.
    for (text, expected) in [
        ("   ", 3),
        ("  *m", 2),
        ("m /  ", 5),
        ("m**s", 2),
        ("( )", 2),
        ("(m * s  ", 8),
        ("m )", 2),
        ("m s", 2),
        ("m^  ", 4),
        ("m^+", 3),
        ("m^- 2", 3),
        ("m^2^1", 3),
        ("m2", 1),
        ("m\t*s", 1),
        ("m\n", 1),
        ("μm", 0),
        ("µm * (s", 8),
        ("µm ^ +", 7),
        ("µm ^ -100", 6),
    ] {
        assert!(
            matches!(parse_unit(text), Err(Error::Syntax { position, .. }) if position == expected),
            "{text:?}: {:?}",
            parse_unit(text)
        );
    }
}

#[test]
fn text_and_lookup_adverse_symbols() {
    assert!(matches!(
        find_unit(""),
        Err(Error::UnknownUnit { position: 0 })
    ));
    for (symbol, forbidden) in [
        ("not_a_unit", false),
        ("pa", false),
        ("MOL", false),
        ("Kg", false),
        ("mkg", true),
        ("kft", true),
        ("kdegC", true),
        ("damkg", false),
    ] {
        let lookup = find_unit(symbol).unwrap_err();
        if forbidden {
            assert!(matches!(lookup, Error::PrefixNotAllowed { position: 0 }));
        } else {
            assert!(matches!(lookup, Error::UnknownUnit { position: 0 }));
        }
        let text = format!("µm / {symbol}");
        let parsed = parse_unit(&text).unwrap_err();
        assert!(
            match parsed {
                Error::PrefixNotAllowed { position: 6 } => forbidden,
                Error::UnknownUnit { position: 6 } => !forbidden,
                _ => false,
            },
            "{symbol}: {parsed:?}"
        );
    }
    for symbol in ["", "K", "DA", "µµ", " k"] {
        assert!(matches!(
            find_prefix(symbol),
            Err(Error::UnknownUnit { position: 0 })
        ));
    }
}

fn argument_role(a: &ricemath_units_glue::Argument) -> &'static str {
    match a.role {
        ricemath_units_glue::Role::Input => "input",
        ricemath_units_glue::Role::Output => "output",
    }
}

fn fresh_exact_result(function: &str, args: &str) -> Result<String, Error> {
    let a = common::args(args);
    match function {
        "find_unit" => find_unit(args).map(|u| common::unit_text(&u)),
        "find_prefix" => {
            find_prefix(args).map(|p| format!("{}|{}|{}", p.symbol, p.name, p.exponent))
        }
        "parse_unit" => parse_unit(args).map(|u| common::unit_text(&u)),
        "symbol_of" => symbol_of(&unit_of(args)).map(str::to_string),
        "format_base" => {
            let d: Vec<i32> = a.iter().map(|x| x.parse().unwrap()).collect();
            let dimension = Dimension::new(d[0], d[1], d[2], d[3], d[4], d[5], d[6]);
            let mut buf = [0; 128];
            format_base(dimension, &mut buf).map(str::to_string)
        }
        "arguments" => arguments(a[0], a[1], a[2]).map(|rows| {
            format!(
                "{}|{}",
                rows.len(),
                rows.iter()
                    .map(|r| format!("{}:{}", r.name, argument_role(r)))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        }),
        "find_argument" => find_argument(a[0], a[1], a[2], a[3]).map(|r| {
            format!(
                "{}|{}|{}|{}",
                argument_role(r),
                r.stated,
                r.expression,
                common::unit_text(&r.unit)
            )
        }),
        "check_argument" => {
            let row = find_argument(a[0], a[1], a[2], a[3])?;
            check_argument(row, &unit_of(a[4])).map(|c| common::conversion_text(&c))
        }
        _ => panic!("unexpected fresh function {function}"),
    }
}

#[test]
fn fresh_text_and_signature_exact_o_and_x() {
    let fresh = include_str!("sverif/generated/fresh_points.tsv");
    let old = include_str!("fixtures/exact.tsv");
    let mut counts = std::collections::BTreeMap::new();
    for line in fresh.lines().filter(|l| l.starts_with("exact:")) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 8);
        let function = f[0].strip_prefix("exact:").unwrap();
        assert!(
            !old.lines().any(|l| {
                let fields: Vec<_> = l.split('\t').collect();
                fields.first() == Some(&function) && fields.get(1) == Some(&f[2])
            }),
            "not fresh: {function} {}",
            f[2]
        );
        let result = fresh_exact_result(function, f[2]);
        let actual = match result {
            Ok(value) => value,
            Err(error) => common::code(&error),
        };
        assert_eq!(actual, f[4], "{function} {}", f[2]);
        if f[7] != "-" {
            let u = match function {
                "parse_unit" => parse_unit(f[2]).unwrap(),
                "find_unit" => find_unit(f[2]).unwrap(),
                _ => panic!("unexpected X for {function}"),
            };
            let x: f64 = f[7].parse().unwrap();
            let value = factor_value::<f64>(&u).unwrap();
            assert!((value - x).abs() <= 8.0 * f64::EPSILON * x.abs());
        }
        *counts.entry(function).or_insert(0) += 1;
    }
    for function in [
        "find_unit",
        "find_prefix",
        "format_base",
        "symbol_of",
        "parse_unit",
        "arguments",
        "find_argument",
        "check_argument",
    ] {
        assert!(
            counts.get(function).copied().unwrap_or(0) >= 3,
            "{function}: {counts:?}"
        );
    }
}

fn check_text_source_audit(report: &str) {
    // Given the scoped public names and pinned source records, the audit names evidence or gaps.
    for line in include_str!("../src/lib.rs")
        .lines()
        .filter(|l| l.starts_with("pub use "))
    {
        let Some((_, names)) = line.split_once('{') else {
            continue;
        };
        for name in names.trim_end_matches("};").split(',').map(str::trim) {
            assert!(report.contains(name), "unclassified public item {name}");
        }
    }
    for line in include_str!("../src/generated/signatures.rs")
        .lines()
        .filter(|l| l.starts_with("//! ricemath-"))
    {
        let pin = line.split_whitespace().nth(2).unwrap();
        assert!(report.contains(pin), "missing pinned source {pin}");
    }
    for required in [
        "### D1.13 and D6.3 source inventory and missing inputs",
        "### D6.1-D6.5 public item checklist",
        "### D6.6 proposed corrections (PLAN left untouched)",
        "Original pinned spec/**/*.yaml",
        "read direct",
        "missing/none",
        ".github/workflows/ci.yml",
        "present D5 surfaces remain required",
        "standalone",
        "gap",
    ] {
        assert!(
            report.contains(required),
            "missing audit evidence {required}"
        );
    }
}
