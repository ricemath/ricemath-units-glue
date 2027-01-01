//! SVERIF checks: the fresh oracle points of `tests/sverif/generated/fresh_points.tsv` (route O,
//! made by `tools/sverif/fresh_points.py`) and the edge cases and properties of `docs/sverif/dod.md`.
mod tool_present;
use tool_present::tool_present;

mod common;
mod generated_forms;

use common::{Out, unit_of};
use ricemath_units_glue::algebra::factor_value;
use ricemath_units_glue::batch::{convert_slice, converter};
use ricemath_units_glue::convert::convert;
use ricemath_units_glue::{Error, Float, rational};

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

/// True when `python3` cannot start: the test then prints a SKIP reason and returns.
fn python3_missing() -> bool {
    !tool_present("python3", "--version")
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
    ARGUMENTS, BASE_COUNT, Dimension, Fraction, PREFIXES, UNITS, arguments, check_argument,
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
    let r = rational::new(6, -4).unwrap();
    assert_eq!((r.numer(), r.denom()), (-3, 2));
    assert_eq!(r.to_float::<f64>(), Some(-1.5));
    assert_eq!(r.to_float::<f32>(), Some(-1.5f32));
    assert!(rational::new(1, 0).is_err());
    assert!(
        rational::new(i128::MAX, 1)
            .unwrap()
            .checked_mul(rational::from_int(2).unwrap())
            .is_none()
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
    assert_eq!(p.factor(), rational::from_int(1).unwrap());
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
    assert_eq!(c.factor(), rational::powi(ft.factor(), 3).unwrap());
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
    assert_eq!(c.ratio(), rational::div(ft.factor(), m.factor()).unwrap());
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
        rational::from_int(32).unwrap(),
        &unit_of("degF"),
        &unit_of("degC"),
    )
    .unwrap();
    assert!(r.is_zero());
    let r = convert_exact(
        rational::from_int(1).unwrap(),
        &unit_of("ft"),
        &unit_of("m"),
    )
    .unwrap();
    assert_eq!(r, unit_of("ft").factor());
    let e = convert_exact(
        rational::from_int(1).unwrap(),
        &unit_of("deg"),
        &unit_of("rad"),
    );
    assert!(e.is_err());
}

#[test]
fn d2_9_lookup_prefix() {
    let km = find_unit("km").unwrap();
    assert_eq!(km.factor(), rational::from_int(1000).unwrap());
    let min = find_unit("min").unwrap();
    assert_eq!(min.factor(), rational::from_int(60).unwrap());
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
            let scale = rational::from_int(10)
                .unwrap()
                .checked_powi(prefix.exponent)
                .unwrap();
            let actual = find_unit(&symbol).unwrap();
            assert_eq!(actual.dimension(), row.unit.dimension());
            assert_eq!(
                actual.factor(),
                rational::mul(row.unit.factor(), scale).unwrap()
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
    // Preserve the historical grade contract without assigning a grade to these repairs.
    let history = report
        .split("## Open-finding repair dispositions")
        .next()
        .unwrap();
    let marker: Vec<_> = history
        .trim_end()
        .lines()
        .last()
        .unwrap()
        .split_whitespace()
        .collect();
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
    let followups = followups
        .split("## Repair dispositions for the open findings")
        .next()
        .unwrap()
        .trim_end();
    if grade == "A" {
        assert_eq!(followups, "No follow-up rows: grade A.\n");
    } else {
        let blocks: Vec<_> = followups.trim().split("\n\n").collect();
        assert!((1..=6).contains(&blocks.len()));
        for (i, block) in blocks.iter().enumerate() {
            assert!(block.starts_with(&format!("KEY_TAIL: SVERIF-FIX-R4-{}-", i + 1)));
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
        ("m /  ", 5),
        ("m**s", 2),
        ("( )", 2),
        ("(m * s  ", 8),
        ("m s", 2),
        ("m^  ", 4),
        ("m^+", 3),
        ("m^- 2", 3),
        ("m2", 1),
        ("μm", 0),
        ("µm * (s", 8),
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
        ("MOL", false),
        ("mkg", true),
        ("kft", true),
        ("damkg", false),
    ] {
        let is = |e: Error, at: usize| match e {
            Error::PrefixNotAllowed { position } => forbidden && position == at,
            Error::UnknownUnit { position } => !forbidden && position == at,
            _ => false,
        };
        assert!(is(find_unit(symbol).unwrap_err(), 0), "{symbol}");
        let parsed = parse_unit(&format!("µm / {symbol}")).unwrap_err();
        assert!(is(parsed, 6), "{symbol}");
    }
    for symbol in ["", "K", "DA", "µµ", " k"] {
        let e = find_prefix(symbol);
        assert!(matches!(e, Err(Error::UnknownUnit { position: 0 })));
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
            let names = rows
                .iter()
                .map(|r| format!("{}:{}", r.name, argument_role(r)));
            format!("{}|{}", rows.len(), names.collect::<Vec<_>>().join(","))
        }),
        "find_argument" => find_argument(a[0], a[1], a[2], a[3]).map(|r| {
            let unit = common::unit_text(&r.unit);
            format!("{}|{}|{}|{unit}", argument_role(r), r.stated, r.expression)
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
    let names = "find_unit find_prefix format_base symbol_of parse_unit arguments find_argument check_argument";
    for function in names.split(' ') {
        assert!(
            counts.get(function).copied().unwrap_or(0) >= 3,
            "{function}: {counts:?}"
        );
    }
}

fn check_text_source_audit(report: &str) {
    // Given the scoped public names and pinned source records, the audit names evidence or gaps.
    // Generated number forms share the plain function's source audit.
    let generated = generated_forms::names();
    for line in include_str!("../src/lib.rs")
        .lines()
        .filter(|l| l.starts_with("pub use "))
    {
        let Some((_, names)) = line.split_once('{') else {
            continue;
        };
        for name in names.trim_end_matches("};").split(',').map(str::trim) {
            if generated.contains(name) {
                continue;
            }
            assert!(report.contains(name), "unclassified public item {name}");
        }
    }
    for line in include_str!("../src/generated/signatures.rs")
        .lines()
        .filter(|l| l.starts_with("//! ricemath-"))
    {
        let pin = line
            .split_whitespace()
            .nth(2)
            .unwrap()
            .trim_end_matches(':');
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
    ] {
        assert!(
            report.contains(required),
            "missing audit evidence {required}"
        );
    }
}

// ---- Fix R2-1: core numeric verification (D3.2-D3.7, D3.9, D3.10, D3.17, D4.5, D4.7, D4.9, D4.16). ----
// Given values come from a fixed linear congruential sequence; expected values come from the exact unit
// definitions (ft = 381/1250 m, in = 127/5000 m, mi = 201168/125 m) and from `convert_exact`, not from the
// float path under test.

fn r(n: i128, d: i128) -> Fraction {
    rational::new(n, d).unwrap()
}

/// Fresh finite values: odd multiples of 2^-12 with at most 20 significant bits, so exact in both types.
fn fresh_values(count: usize, seed: u64) -> Vec<(i128, f64)> {
    let mut s = seed;
    (0..count)
        .map(|_| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let n = i32::try_from((s >> 44) & 0xF_FFFF).unwrap_or(0) - 0x8_0000;
            (i128::from(n), f64::from(n) / 4096.0)
        })
        .collect()
}

#[test]
fn r2_algebra_and_conversion_exact_fields() {
    let (ft, inch, mi, m) = (unit_of("ft"), unit_of("in"), unit_of("mi"), unit_of("m"));
    // product: three independent cases
    assert_eq!(product(&ft, &inch).unwrap().factor(), r(48387, 6_250_000));
    assert_eq!(product(&ft, &m).unwrap().factor(), r(381, 1250));
    assert_eq!(
        product(&mi, &ft).unwrap().dimension(),
        Dimension::new(0, 2, 0, 0, 0, 0, 0)
    );
    // quotient
    assert_eq!(quotient(&ft, &inch).unwrap().factor(), r(12, 1));
    assert_eq!(
        quotient(&ft, &inch).unwrap().dimension(),
        Dimension::new(0, 0, 0, 0, 0, 0, 0)
    );
    assert_eq!(quotient(&mi, &ft).unwrap().factor(), r(5280, 1));
    assert_eq!(quotient(&m, &inch).unwrap().factor(), r(5000, 127));
    // power
    assert_eq!(power(&ft, 2).unwrap().factor(), r(145_161, 1_562_500));
    assert_eq!(power(&inch, -1).unwrap().factor(), r(5000, 127));
    assert_eq!(power(&mi, 0).unwrap().factor(), r(1, 1));
    // root
    assert_eq!(root(&power(&ft, 2).unwrap(), 2).unwrap(), ft);
    assert_eq!(root(&power(&inch, 4).unwrap(), 4).unwrap(), inch);
    assert_eq!(root(&power(&mi, 3).unwrap(), 3).unwrap(), mi);
}

#[test]
fn r2_conversion_fields_and_factor_values() {
    let (ft, inch, mi) = (unit_of("ft"), unit_of("in"), unit_of("mi"));
    // conversion fields
    for (a, b, ratio) in [
        (&mi, &ft, r(5280, 1)),
        (&ft, &inch, r(12, 1)),
        (&inch, &ft, r(1, 12)),
    ] {
        let c = conversion(a, b).unwrap();
        assert_eq!((c.ratio(), c.pi()), (ratio, 0));
        assert!(c.zero().is_zero());
    }
    // convert_exact on the two temperature fixed points and the 212 degF boiling definition
    let (f, c) = (unit_of("degF"), unit_of("degC"));
    for (v, want) in [(32, 0), (212, 100), (-40, -40)] {
        let y = convert_exact(rational::from_int(v).unwrap(), &f, &c).unwrap();
        assert_eq!(y, rational::from_int(want).unwrap());
    }
    // factor_value: three units, both types
    for (u, num, den) in [("ft", 381, 1250), ("in", 127, 5000), ("mi", 201_168, 125)] {
        let x = f64::from(num) / f64::from(den);
        let y = factor_value::<f64>(&unit_of(u)).unwrap();
        assert!((y - x).abs() <= 0.5 * f64::EPSILON * x, "{u}");
        let y = factor_value::<f32>(&unit_of(u)).unwrap().to_f64();
        assert!(
            (y - x).abs() <= 0.5 * f64::from(f32::EPSILON) * x + f64::from(f32::MIN_POSITIVE),
            "{u}"
        );
    }
}

fn bits<T: Float>(v: &[T]) -> Vec<u64> {
    v.iter().map(|x| x.to_f64().to_bits()).collect()
}

/// Every entry path on one overflowing or invalid input: same error, slice unchanged.
fn boundary_matrix<T: Float>() {
    let (m, ft) = (unit_of("m"), unit_of("ft"));
    // overflow: MAX metres in feet does not fit
    for big in [T::MAX, -T::MAX] {
        let want = convert(big, &m, &ft).unwrap_err();
        assert!(matches!(want, Error::NoValue { .. }));
        assert_eq!(
            converter::<T>(&m, &ft).unwrap().apply(big).unwrap_err(),
            want
        );
        assert_eq!(convert_text(big, "m", "ft").unwrap_err(), want);
        for i in 0..4 {
            let mut v = [T::from_f64(1.5); 4];
            v[i] = big;
            let before = bits(&v);
            assert_eq!(convert_slice(&mut v, &m, &ft).unwrap_err(), want);
            assert_eq!(bits(&v), before, "overflow at {i}");
        }
    }
    // a value that fits just below the limit converts on every path and agrees
    let ok = T::from_f64(T::MAX.to_f64() / 4.0);
    let y = convert(ok, &m, &ft).unwrap();
    assert_eq!(
        converter::<T>(&m, &ft)
            .unwrap()
            .apply(ok)
            .unwrap()
            .to_f64()
            .to_bits(),
        y.to_f64().to_bits()
    );
}

fn mismatch_and_zero_points<T: Float>() {
    let (m, kg) = (unit_of("m"), unit_of("kg"));
    // dimension mismatch: full fields on every path, slice unchanged
    let want = Error::DimensionMismatch {
        from: m.dimension(),
        to: kg.dimension(),
    };
    assert_eq!(convert(T::ONE, &m, &kg).unwrap_err(), want);
    assert_eq!(converter::<T>(&m, &kg).err().unwrap(), want);
    assert_eq!(convert_text(T::ONE, "m", "kg").unwrap_err(), want);
    assert_eq!(conversion(&m, &kg).unwrap_err(), want);
    assert_eq!(
        convert_exact(rational::from_int(1).unwrap(), &m, &kg).unwrap_err(),
        want
    );
    let mut v = [T::from_f64(2.0), T::from_f64(-0.0), T::from_f64(3.0)];
    let before = bits(&v);
    assert_eq!(convert_slice(&mut v, &m, &kg).unwrap_err(), want);
    assert_eq!(bits(&v), before);
    // zero points on every path, both signs of zero
    let (f, k) = (unit_of("degF"), unit_of("K"));
    let x = convert(T::from_f64(32.0), &f, &k).unwrap().to_f64();
    assert!((x - 273.15).abs() <= 4.0 * T::EPSILON.to_f64() * 273.15);
    let c = converter::<T>(&f, &k).unwrap();
    assert_eq!(
        c.apply(T::from_f64(32.0)).unwrap().to_f64().to_bits(),
        x.to_bits()
    );
    assert_eq!(
        convert_text(T::from_f64(32.0), "degF", "K")
            .unwrap()
            .to_f64()
            .to_bits(),
        x.to_bits()
    );
    let mut s = [T::from_f64(32.0)];
    convert_slice(&mut s, &f, &k).unwrap();
    assert_eq!(s[0].to_f64().to_bits(), x.to_bits());
    let zero = convert(T::ZERO, &unit_of("degC"), &k).unwrap().to_f64();
    assert!((zero - 273.15).abs() <= 4.0 * T::EPSILON.to_f64() * 273.15);
    assert_eq!(
        convert(-T::ZERO, &unit_of("degC"), &k)
            .unwrap()
            .to_f64()
            .to_bits(),
        zero.to_bits()
    );
}

#[test]
fn r2_boundary_matrix_both_types() {
    boundary_matrix::<f64>();
    boundary_matrix::<f32>();
    mismatch_and_zero_points::<f64>();
    mismatch_and_zero_points::<f32>();
}

#[test]
fn r2_algebra_obstructions_have_error_fields() {
    let (ft, m, mi) = (unit_of("ft"), unit_of("m"), unit_of("mi"));
    // factor overflow: i128 limit reached by repeated powers
    let big = power(&mi, 10).unwrap_or(mi);
    for k in [20, 40, 80] {
        assert!(
            matches!(power(&big, k), Err(Error::NoValue { .. })),
            "power {k}"
        );
    }
    assert!(matches!(power(&ft, i32::MAX), Err(Error::NoValue { .. })));
    // a root that is not exact: ft has factor 381/1250, no square root
    assert!(matches!(root(&ft, 2), Err(Error::InvalidInput { .. })));
    assert!(matches!(root(&ft, 0), Err(Error::InvalidInput { .. })));
    // dimension obstruction: odd exponent of m under a square root
    assert!(matches!(root(&m, 2), Err(Error::InvalidInput { .. })));
}

fn properties<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let (m, ft, psi, pa) = (unit_of("m"), unit_of("ft"), unit_of("psi"), unit_of("Pa"));
    let vals = fresh_values(200, 7);
    for (a, b) in [(&m, &ft), (&psi, &pa)] {
        for &(n, v) in &vals {
            let x = T::from_f64(v);
            // D4.5: round trip within 2 eps (relative)
            let there = convert(x, a, b).unwrap();
            let back = convert(there, b, a).unwrap();
            assert!(
                (back.to_f64() - v).abs() <= 2.0 * eps * v.abs(),
                "round trip {v}: {}",
                back.to_f64()
            );
            // D4.7: float against exact within B (k = 4)
            let ex = convert_exact(rational::new(n, 4096).unwrap(), a, b).unwrap();
            let want = ex.to_float::<f64>().unwrap();
            let got = there.to_f64();
            assert!(
                (got - want).abs() <= 4.0 * (eps * want.abs() + T::MIN_POSITIVE.to_f64()),
                "{v}: {got:e} vs {want:e}"
            );
        }
    }
}

#[test]
fn r2_round_trip_and_exact_agreement_both_types() {
    properties::<f64>();
    properties::<f32>();
}

fn monotone<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let pairs = [
        ("m", "ft"),
        ("degF", "K"),
        ("degC", "degF"),
        ("degF", "degC"),
        ("psi", "Pa"),
    ];
    for (a, b) in pairs {
        let (ua, ub) = (unit_of(a), unit_of(b));
        let zero: f64 = if a.starts_with("deg") {
            if a == "degF" { 32.0 } else { 0.0 }
        } else {
            0.0
        };
        // ordered values, then the neighbors of the zero point of the source unit
        let mut xs: Vec<f64> = fresh_values(100, 11).into_iter().map(|(_, v)| v).collect();
        xs.extend((-16..=16).map(|i| zero + f64::from(i) * zero.abs().max(1.0) * eps / 2.0));
        let mut xs: Vec<T> = xs.into_iter().map(T::from_f64).collect();
        xs.sort_by(|p, q| p.to_f64().total_cmp(&q.to_f64()));
        let ys: Vec<f64> = xs
            .iter()
            .map(|&x| convert(x, &ua, &ub).unwrap().to_f64())
            .collect();
        for w in ys.windows(2) {
            assert!(w[0] <= w[1], "{a}->{b}: {} > {}", w[0], w[1]);
        }
    }
}

#[test]
fn r2_ordered_and_zero_neighbor_maps_are_nondecreasing() {
    monotone::<f64>();
    monotone::<f32>();
}

#[test]
fn r2_overflow_and_nan_placements_preserve_slice_bits() {
    fn run<T: Float>() {
        let (m, ft) = (unit_of("m"), unit_of("ft"));
        let nan = T::from_f64(f64::NAN);
        for len in 1..=5usize {
            for i in 0..len {
                for bad in [T::MAX, -T::MAX, nan, T::from_f64(f64::INFINITY)] {
                    let mut v = vec![T::from_f64(0.25); len];
                    v[i] = bad;
                    // a second bad value after the first must not change the reported error
                    let before = bits(&v);
                    assert!(convert_slice(&mut v, &m, &ft).is_err());
                    assert_eq!(bits(&v), before, "len {len} at {i}");
                }
            }
        }
        // a NaN with a payload keeps its bits
        let mut v = [
            T::ONE,
            f64::from_bits(0x7ff8_0000_0000_1234).into_float::<T>(),
        ];
        let before = bits(&v);
        assert!(convert_slice(&mut v, &m, &ft).is_err());
        assert_eq!(bits(&v), before);
    }
    trait IntoFloat {
        fn into_float<T: Float>(self) -> T;
    }
    impl IntoFloat for f64 {
        fn into_float<T: Float>(self) -> T {
            T::from_f64(self)
        }
    }
    run::<f64>();
    run::<f32>();
}

// ---- R3-2: fresh per-export checks of the C library (D5.2, D5.3, D5.4, D5.8, D5.13). ----
// The test builds the C library into a private target folder, compiles the C driver below with
// `cc`, runs every export on the fresh O points, and compares each line with the core record.

use core::fmt::Write as _;
use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const C_DRIVER: &str = r#"
/* SVERIF fresh driver: calls every C export on the fresh O points (tests/sverif.rs). */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_unitsglue.h"

static RmUnitsglueErrorDetail det;

static void pre(void *out, size_t n) {
    memset(out, 0xA5, n);
    memset(&det, 0x5A, sizeof det);
}

/* Prints the kind; checks the write order of output and detail (D5.4). */
static int post(const char *name, int32_t c, const void *out, size_t n) {
    const unsigned char *p = (const unsigned char *)out;
    const unsigned char *d = (const unsigned char *)&det;
    size_t i;
    printf("%s %d", name, (int)(c & 255));
    if (c == 0) {
        for (i = 0; i < sizeof det; i++) {
            if (d[i] != 0) { printf(" BAD-DETAIL-NOT-ZERO"); break; }
        }
    } else {
        for (i = 0; i < n; i++) {
            if (p[i] != 0xA5) { printf(" BAD-OUTPUT-WRITTEN"); break; }
        }
        if (det.code != c) printf(" BAD-DETAIL-CODE");
        if (memchr(det.field, 0, sizeof det.field) == NULL || memchr(det.reason, 0, sizeof det.reason) == NULL)
            printf(" BAD-DETAIL-TEXT");
    }
    return c == 0;
}

static void i128(RmUnitsglueI128 v) { printf("%lld:%llu", (long long)v.hi, (unsigned long long)v.lo); }
static void rat(RmUnitsglueRational r) { printf(" "); i128(r.num); printf("/"); i128(r.den); }
static void text(RmUnitsglueText t) { printf(" %.*s", (int)t.len, (const char *)t.ptr); }
static void conv(const RmUnitsglueConversion *c) { rat(c->ratio); printf(" %d", (int)c->pi); rat(c->zero); }
static void bits64(double x) { uint64_t b; memcpy(&b, &x, 8); printf(" %016llx", (unsigned long long)b); }
static void bits32(float x) { uint32_t b; memcpy(&b, &x, 4); printf(" %08lx", (unsigned long)b); }
static void line(void) { printf("\n"); }

#define UNIT_FIELDS(u) do { int k_; for (k_ = 0; k_ < 7; k_++) printf("%s%d", k_ ? "," : " ", (int)(u).exponents[k_]); \
    printf(" %d ", (int)(u).pi); i128((u).factor_num); printf("/"); i128((u).factor_den); printf(" "); \
    i128((u).offset_num); printf("/"); i128((u).offset_den); } while (0)

#define DEFINE_ROW(NAME, SUF, UT, FT, BITS)                                                          \
static void NAME(const char *from, const char *to, double v64) {                                     \
    UT a, b, o; FT y; RmUnitsglueConversion c; RmUnitsglueRational r, q = {{7, 0}, {2, 0}};         \
    RmUnitsgluePrefix px; RmUnitsglueText t; uint8_t buf[128]; size_t len; int ok_a, ok_b;           \
    FT v = (FT)v64;                                                                                  \
    pre(&a, sizeof a); ok_a = post("parse_unit" #SUF, rm_unitsglue_parse_unit##SUF((const uint8_t *)from, strlen(from), &a, &det), &a, sizeof a); \
    if (ok_a) { UNIT_FIELDS(a); BITS(a.value); } line();                                              \
    pre(&b, sizeof b); ok_b = post("parse_unit" #SUF, rm_unitsglue_parse_unit##SUF((const uint8_t *)to, strlen(to), &b, &det), &b, sizeof b); \
    if (ok_b) { UNIT_FIELDS(b); BITS(b.value); } line();                                              \
    pre(&o, sizeof o); if (post("find_unit" #SUF, rm_unitsglue_find_unit##SUF((const uint8_t *)from, strlen(from), &o, &det), &o, sizeof o)) { UNIT_FIELDS(o); BITS(o.value); } line(); \
    pre(&px, sizeof px); if (post("find_prefix" #SUF, rm_unitsglue_find_prefix##SUF((const uint8_t *)from, strlen(from), &px, &det), &px, sizeof px)) { text(px.symbol); text(px.name); printf(" %d", (int)px.exponent); } line(); \
    pre(&y, sizeof y); if (post("convert_text" #SUF, rm_unitsglue_convert_text##SUF(v, (const uint8_t *)from, strlen(from), (const uint8_t *)to, strlen(to), &y, &det), &y, sizeof y)) BITS(y); line(); \
    if (!ok_a || !ok_b) return;                                                                      \
    pre(&y, sizeof y); if (post("convert" #SUF, rm_unitsglue_convert##SUF(v, &a, &b, &y, &det), &y, sizeof y)) BITS(y); line(); \
    pre(&y, sizeof y); if (post("factor_value" #SUF, rm_unitsglue_factor_value##SUF(&a, &y, &det), &y, sizeof y)) BITS(y); line(); \
    pre(&c, sizeof c); if (post("conversion" #SUF, rm_unitsglue_conversion##SUF(&a, &b, &c, &det), &c, sizeof c)) conv(&c); line(); \
    pre(&r, sizeof r); if (post("convert_exact" #SUF, rm_unitsglue_convert_exact##SUF(&q, &a, &b, &r, &det), &r, sizeof r)) rat(r); line(); \
    pre(&o, sizeof o); if (post("product" #SUF, rm_unitsglue_product##SUF(&a, &b, &o, &det), &o, sizeof o)) { UNIT_FIELDS(o); BITS(o.value); } line(); \
    pre(&o, sizeof o); if (post("quotient" #SUF, rm_unitsglue_quotient##SUF(&a, &b, &o, &det), &o, sizeof o)) { UNIT_FIELDS(o); BITS(o.value); } line(); \
    pre(&o, sizeof o); if (post("power" #SUF, rm_unitsglue_power##SUF(&a, 2, &o, &det), &o, sizeof o)) { UNIT_FIELDS(o); BITS(o.value); } line(); \
    pre(&o, sizeof o); if (post("root" #SUF, rm_unitsglue_root##SUF(&a, 2, &o, &det), &o, sizeof o)) { UNIT_FIELDS(o); BITS(o.value); } line(); \
    pre(&t, sizeof t); if (post("symbol_of" #SUF, rm_unitsglue_symbol_of##SUF(&a, &t, &det), &t, sizeof t)) text(t); line(); \
    memset(buf, 0, sizeof buf);                                                                      \
    pre(&len, sizeof len); if (post("format_base" #SUF, rm_unitsglue_format_base##SUF((const int32_t (*)[7])&a.exponents, buf, sizeof buf, &len, &det), &len, sizeof len)) printf(" %.*s", (int)len, (const char *)buf); line(); \
}

DEFINE_ROW(row64, , RmUnitsglueUnit, double, bits64)
DEFINE_ROW(row32, _f32, RmUnitsglueUnit_f32, float, bits32)

#define DEFINE_SIG(NAME, SUF, AT)                                                                    \
static void NAME(const char *k, const char *f, const char *v, const char *n) {                       \
    AT rows[64], row; RmUnitsglueConversion c; size_t count = 0, i;                                  \
    pre(&count, sizeof count); if (post("arguments" #SUF, rm_unitsglue_arguments##SUF((const uint8_t *)k, strlen(k), (const uint8_t *)f, strlen(f), (const uint8_t *)v, strlen(v), rows, 64, &count, &det), &count, sizeof count)) { \
        printf(" %zu", count); for (i = 0; i < count; i++) { text(rows[i].name); printf(":%d", (int)rows[i].role); } } line(); \
    pre(&row, sizeof row); if (!post("find_argument" #SUF, rm_unitsglue_find_argument##SUF((const uint8_t *)k, strlen(k), (const uint8_t *)f, strlen(f), (const uint8_t *)v, strlen(v), (const uint8_t *)n, strlen(n), &row, &det), &row, sizeof row)) { line(); return; } \
    printf(" %d", (int)row.role); text(row.stated); text(row.expression); UNIT_FIELDS(row.unit); line(); \
    pre(&c, sizeof c); if (post("check_argument" #SUF, rm_unitsglue_check_argument##SUF(&row, &row.unit, &c, &det), &c, sizeof c)) conv(&c); line(); \
}

DEFINE_SIG(sig64, , RmUnitsglueArgument)
DEFINE_SIG(sig32, _f32, RmUnitsglueArgument_f32)

int main(void) {
    char l[512];
    while (fgets(l, sizeof l, stdin)) {
        char *f[5]; int n = 0; char *s = l;
        l[strcspn(l, "\n")] = 0;
        while (n < 5) { f[n++] = s; s = strchr(s, '\t'); if (!s) break; *s++ = 0; }
        if (n == 4 && l[0] == 'U') { row64(f[1], f[2], strtod(f[3], NULL)); row32(f[1], f[2], strtod(f[3], NULL)); }
        else if (n == 5 && l[0] == 'S') { sig64(f[1], f[2], f[3], f[4]); sig32(f[1], f[2], f[3], f[4]); }
        else { printf("BAD-INPUT\n"); return 1; }
    }
    return 0;
}
"#;

fn c_kind(e: &Error) -> i32 {
    match kind(e) {
        "InvalidInput" => 1,
        "Syntax" => 2,
        "UnknownUnit" => 3,
        "PrefixNotAllowed" => 4,
        "AffineInCompound" => 5,
        "DimensionMismatch" => 6,
        "NoValue" => 7,
        _ => 10,
    }
}

fn limbs(n: i128) -> String {
    let hi = i64::try_from(n >> 64).unwrap();
    let lo = u64::try_from(n & i128::from(u64::MAX)).unwrap();
    format!("{hi}:{lo}")
}

fn rat_text(r: Fraction) -> String {
    format!("{}/{}", limbs(r.numer()), limbs(r.denom()))
}

fn float_bits<T: Float>(x: T) -> String {
    let y = x.to_f64();
    if T::EPSILON.to_f64() > 1e-10 {
        format!(" {:08x}", f32::from_f64(y).to_bits())
    } else {
        format!(" {:016x}", y.to_bits())
    }
}

fn unit_fields(u: &Unit) -> String {
    let e: Vec<String> = u
        .dimension()
        .exponents
        .iter()
        .map(ToString::to_string)
        .collect();
    format!(
        " {} {} {} {}",
        e.join(","),
        u.pi(),
        rat_text(u.factor()),
        rat_text(u.offset())
    )
}

fn unit_record<T: Float>(u: &Unit) -> String {
    let lin = Unit::new(u.dimension(), u.factor(), u.pi()).unwrap();
    format!(
        "{}{}",
        unit_fields(u),
        float_bits(factor_value::<T>(&lin).unwrap())
    )
}

fn conv_text(c: &ricemath_units_glue::Conversion) -> String {
    format!(" {} {} {}", rat_text(c.ratio()), c.pi(), rat_text(c.zero()))
}

fn line_of(name: &str, suf: &str, r: Result<String, Error>) -> String {
    match r {
        Ok(p) => format!("{name}{suf} 0{p}"),
        Err(e) => format!("{name}{suf} {}", c_kind(&e)),
    }
}

/// The lines a driver must print for one `U` row, made by the core. `c_abi`: the C struct rule.
fn core_unit_lines<T: Float>(c_abi: bool, suf: &str, from: &str, to: &str, v: f64) -> Vec<String> {
    let v = T::from_f64(v);
    let mut out = Vec::new();
    let (pa, pb) = (parse_unit(from), parse_unit(to));
    out.push(line_of("parse_unit", suf, pa.map(|u| unit_record::<T>(&u))));
    out.push(line_of("parse_unit", suf, pb.map(|u| unit_record::<T>(&u))));
    out.push(line_of(
        "find_unit",
        suf,
        find_unit(from).map(|u| unit_record::<T>(&u)),
    ));
    let px = find_prefix(from).map(|p| format!(" {} {} {}", p.symbol, p.name, p.exponent));
    out.push(line_of("find_prefix", suf, px));
    let ct = convert_text(v, from, to).map(float_bits);
    out.push(line_of("convert_text", suf, ct));
    let (Ok(a), Ok(b)) = (pa, pb) else {
        return out;
    };
    // The C struct carries no affine construction: an affine unit comes back as InvalidInput.
    let lin = |u: Unit| {
        if c_abi && u.is_affine() {
            Err(Error::InvalidInput {
                name: "unit",
                reason: "affine",
            })
        } else {
            Ok(u)
        }
    };
    let (la, lb) = (lin(a), lin(b));
    let both = || -> Result<_, Error> { Ok((la?, lb?)) };
    let rec = |u: Unit| unit_record::<T>(&u);
    let half = rational::new(7, 2).unwrap();
    out.push(line_of(
        "convert",
        suf,
        both().and_then(|(a, b)| convert(v, &a, &b)).map(float_bits),
    ));
    out.push(line_of(
        "factor_value",
        suf,
        la.and_then(|a| factor_value::<T>(&a)).map(float_bits),
    ));
    let c = both().and_then(|(a, b)| conversion(&a, &b));
    out.push(line_of("conversion", suf, c.map(|c| conv_text(&c))));
    let x = both().and_then(|(a, b)| convert_exact(half, &a, &b));
    out.push(line_of(
        "convert_exact",
        suf,
        x.map(|r| format!(" {}", rat_text(r))),
    ));
    let p = both().and_then(|(a, b)| product(&a, &b));
    out.push(line_of("product", suf, p.map(rec)));
    let q = both().and_then(|(a, b)| quotient(&a, &b));
    out.push(line_of("quotient", suf, q.map(rec)));
    out.push(line_of(
        "power",
        suf,
        la.and_then(|a| power(&a, 2)).map(rec),
    ));
    out.push(line_of("root", suf, la.and_then(|a| root(&a, 2)).map(rec)));
    let s = la.and_then(|a| symbol_of(&a)).map(|s| format!(" {s}"));
    out.push(line_of("symbol_of", suf, s));
    let mut buf = [0; 128];
    let f = format_base(a.dimension(), &mut buf).map(|s| format!(" {s}"));
    out.push(line_of("format_base", suf, f));
    out
}

/// The lines a driver must print for one `S` row, made by the core.
fn core_signature_lines(c_abi: bool, suf: &str, [k, f, v, n]: [&str; 4]) -> Vec<String> {
    let role = |a: &ricemath_units_glue::Argument| match argument_role(a) {
        "input" => 0,
        _ => 1,
    };
    let rows = arguments(k, f, v).map(|rows| {
        let names = rows.iter().fold(String::new(), |mut acc, r| {
            let _ = write!(acc, " {}:{}", r.name, role(r));
            acc
        });
        format!(" {}{names}", rows.len())
    });
    let mut out = vec![line_of("arguments", suf, rows)];
    match find_argument(k, f, v, n) {
        Err(e) => out.push(line_of("find_argument", suf, Err(e))),
        Ok(row) => {
            let rec = format!(
                " {} {} {}{}",
                role(row),
                row.stated,
                row.expression,
                unit_fields(&row.unit)
            );
            out.push(line_of("find_argument", suf, Ok(rec)));
            // An affine row unit does not cross the C struct back: InvalidInput, as for `U` rows.
            let c = if c_abi && row.unit.is_affine() {
                Err(Error::InvalidInput {
                    name: "unit",
                    reason: "affine",
                })
            } else {
                check_argument(row, &row.unit).map(|c| conv_text(&c))
            };
            out.push(line_of("check_argument", suf, c));
        }
    }
    out
}

/// Runs `command` with `input` on stdin and returns its stdout.
///
/// A driver that exits before it reads all of stdin closes the pipe; that is not an error of the
/// writer. The exit status and the stderr of the driver say what went wrong.
fn pipe(command: &mut Command, input: &str) -> String {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("driver did not start: {command:?}: {e}"));
    let mut stdin = child.stdin.take().unwrap();
    let data = input.to_string();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(data.as_bytes());
    });
    let out = child.wait_with_output().unwrap();
    writer.join().unwrap();
    assert!(
        out.status.success(),
        "driver failed: {command:?}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

fn driver_dir(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Release build of one workspace library into the private target folder `dir/target`.
fn build_library(dir: &Path, args: &[&str]) {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let status = Command::new(cargo)
        .args(["build", "--offline", "--locked", "-j", "2", "--release"])
        .args(args)
        .arg("--manifest-path")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .status()
        .unwrap();
    assert!(status.success(), "cargo build {args:?} failed");
}

fn run_c_driver(input: &str) -> String {
    let root = env!("CARGO_MANIFEST_DIR");
    let dir = driver_dir("sverif-capi");
    build_library(&dir, &["-p", "ricemath-units-glue-capi"]);
    let src = dir.join("driver.c");
    std::fs::write(&src, C_DRIVER).unwrap();
    let exe = dir.join("driver");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-I"])
        .arg(format!("{root}/capi/include"))
        .arg(&src)
        .arg(dir.join("target/release/libricemath_units_glue_capi.a"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .status()
        .unwrap();
    assert!(status.success(), "cc of the C driver failed");
    pipe(&mut Command::new(&exe), input)
}

/// D5.2, D5.8: the binding results meet the oracle digits of each fresh O point.
fn check_against_oracle(pts: &[Point], sizes: &[[usize; 2]], got: &[&str]) {
    let mut it = got.iter();
    let mut checked = 0;
    for (p, size) in pts.iter().zip(sizes) {
        for (wide, n) in [(true, size[0]), (false, size[1])] {
            for l in it.by_ref().take(n) {
                let w: Vec<&str> = l.split(' ').collect();
                let name = w[0].trim_end_matches("_f32");
                let wanted: &[&str] = if p.function == "factor_value" {
                    &["factor_value"]
                } else {
                    &["convert", "convert_text"]
                };
                if !wanted.contains(&name) || w[1] != "0" {
                    continue;
                }
                let y = if wide {
                    f64::from_bits(u64::from_str_radix(w[2], 16).unwrap())
                } else {
                    f64::from(f32::from_bits(u32::from_str_radix(w[2], 16).unwrap()))
                };
                let b = if wide {
                    bound::<f64>(p)
                } else {
                    bound::<f32>(p)
                };
                if p.function == "factor_value" || (p.function == "convert") == wide {
                    assert!((y - p.o).abs() <= b, "{l}: oracle {:e}", p.o);
                    checked += 1;
                }
            }
        }
    }
    assert!(checked >= 28, "only {checked} oracle checks");
}

/// The input of every driver and the lines the core expects: all fresh O points first, then the
/// inputs of all fresh exact rows.
struct Fresh {
    input: String,
    want: Vec<String>,
    points: Vec<Point>,
    sizes: Vec<[usize; 2]>,
}

impl Fresh {
    fn unit_row(&mut self, c_abi: bool, from: &str, to: &str, v: f64) -> [usize; 2] {
        let _ = writeln!(self.input, "U\t{from}\t{to}\t{v:?}");
        let w64 = core_unit_lines::<f64>(c_abi, "", from, to, v);
        let w32 = core_unit_lines::<f32>(c_abi, "_f32", from, to, v);
        let size = [w64.len(), w32.len()];
        self.want.extend(w64);
        self.want.extend(w32);
        size
    }

    fn new(c_abi: bool) -> Self {
        let mut fresh = Self {
            input: String::new(),
            want: Vec::new(),
            points: Vec::new(),
            sizes: Vec::new(),
        };
        let all = points();
        for p in &all {
            // A factor_value point has one unit and no value.
            let (to, v) = if p.function == "factor_value" {
                (&p.from, 1.0)
            } else {
                (&p.to, p.value)
            };
            let size = fresh.unit_row(c_abi, &p.from, to, v);
            fresh.sizes.push(size);
        }
        fresh.points = all;
        let mut signature_rows = 0;
        for line in include_str!("sverif/generated/fresh_points.tsv").lines() {
            let f: Vec<&str> = line.split('\t').collect();
            let Some(function) = f[0].strip_prefix("exact:") else {
                continue;
            };
            match function {
                "arguments" | "find_argument" | "check_argument" => {
                    let a = common::args(f[2]);
                    let row = [a[0], a[1], a[2], a.get(3).copied().unwrap_or("-")];
                    signature_rows += 1;
                    let _ = writeln!(fresh.input, "S\t{}", row.join("\t"));
                    fresh.want.extend(core_signature_lines(c_abi, "", row));
                    fresh.want.extend(core_signature_lines(c_abi, "_f32", row));
                }
                // The unit with the stated dimensions or product: its text goes to every operation.
                "format_base" => {
                    fresh.unit_row(c_abi, f[4], f[4], 1.0);
                }
                "symbol_of" => {
                    let text = f[2].replace(' ', "*");
                    fresh.unit_row(c_abi, &text, &text, 1.0);
                }
                _ => {
                    fresh.unit_row(c_abi, f[2], f[2], 1.0);
                }
            }
        }
        assert!(signature_rows >= 7, "only {signature_rows} signature rows");
        fresh
    }

    fn check(&self, got: &str) {
        let got: Vec<&str> = got.lines().collect();
        assert!(!got.iter().any(|l| l.contains("BAD-")), "D5.4 write order");
        let mut names = BTreeSet::new();
        for (g, w) in got.iter().zip(&self.want) {
            assert_eq!(*g, w.as_str(), "binding differs from the core record");
            names.insert(g.split(' ').next().unwrap().to_string());
        }
        assert_eq!(got.len(), self.want.len(), "driver line count");
        // Every operation with a unit, value, text or signature argument ran, in both types.
        assert_eq!(names.len(), 34, "operations reached: {names:?}");
        check_against_oracle(&self.points, &self.sizes, &got);
    }
}

#[test]
#[cfg(all(unix, not(target_env = "musl")))]
fn r3_2_fresh_c_exports_against_oracle_and_core() {
    if !tool_present("cc", "--version") {
        return;
    }
    let fresh = Fresh::new(true);
    fresh.check(&run_c_driver(&fresh.input));
}

#[test]
fn r3_2_fresh_python_ctypes_against_oracle_and_core() {
    if python3_missing() {
        return;
    }
    let fresh = Fresh::new(true);
    let dir = driver_dir("sverif-python");
    build_library(&dir, &["-p", "ricemath-units-glue-capi"]);
    let script = dir.join("driver.py");
    std::fs::write(&script, PYTHON_DRIVER).unwrap();
    let library = dir.join(format!(
        "target/release/{}ricemath_units_glue_capi{}",
        std::env::consts::DLL_PREFIX,
        std::env::consts::DLL_SUFFIX
    ));
    let got = pipe(
        Command::new("python3")
            .args(["-I", "-B"])
            .arg(&script)
            .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/python"))
            .env("RICEMATH_UNITS_GLUE_LIB", library),
        &fresh.input,
    );
    fresh.check(&got);
}

#[test]
fn r3_2_fresh_wasm_against_oracle_and_core() {
    if !tool_present("node", "--version") {
        return;
    }
    let fresh = Fresh::new(true);
    let dir = driver_dir("sverif-wasm");
    let target = "wasm32-unknown-unknown";
    let package = "ricemath-units-glue-wasm";
    build_library(&dir, &["--target", target, "-p", package]);
    let script = dir.join("driver.mjs");
    std::fs::write(&script, WASM_DRIVER).unwrap();
    let module = format!("target/{target}/release/ricemath_units_glue_wasm.wasm");
    let got = pipe(
        Command::new("node")
            .arg(&script)
            .arg(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/wasm/js/units-glue.js"
            ))
            .arg(dir.join(module)),
        &fresh.input,
    );
    fresh.check(&got);
}

/// D5.13: signed 128 bit integers at and near the limits, as driver input and core lines.
fn signed_limits(input: &mut String) -> Vec<String> {
    let metre = parse_unit("m").unwrap();
    let wide = i128::from(u64::MAX) + 1;
    let near = [-wide - 1, -1, 0, 1, wide];
    [i128::MIN, i128::MIN + 1, i128::MAX]
        .into_iter()
        .chain(near)
        .map(|n| {
            let _ = writeln!(input, "X\t{n}");
            let r = rational::new(n, 1).and_then(|r| convert_exact(r, &metre, &metre));
            line_of("exact", "", r.map(|r| format!(" {}", rat_text(r))))
        })
        .collect()
}

#[test]
fn r3_2_fresh_go_against_oracle_and_core() {
    if !tool_present("go", "version") {
        return;
    }
    // Go takes its own unit values: no C struct rule for affine units.
    let mut fresh = Fresh::new(false);
    let exact = signed_limits(&mut fresh.input);
    let dir = driver_dir("sverif-go");
    let module = "ricemath.com/units-glue";
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/go");
    let go_mod = format!(
        "module sverifdriver\n\ngo 1.24\n\nrequire {module} v0.0.0\n\nreplace {module} => {path:?}\n"
    );
    std::fs::write(dir.join("go.mod"), go_mod).unwrap();
    std::fs::write(dir.join("main.go"), GO_DRIVER).unwrap();
    let got = pipe(
        Command::new("go")
            .args(["run", "."])
            .current_dir(&dir)
            .env("GOWORK", "off")
            .env("GOPROXY", "off")
            .env("GOFLAGS", "-mod=mod")
            .env("GOCACHE", go_cache()),
        &fresh.input,
    );
    let (exact_got, rest): (Vec<&str>, Vec<&str>) =
        got.lines().partition(|l| l.starts_with("exact "));
    assert_eq!(exact_got, exact, "Go signed limits");
    fresh.check(&rest.join("\n"));
}

/// The Go build cache: the caller's own when set, else a private folder of the test target.
fn go_cache() -> PathBuf {
    match std::env::var_os("GOCACHE") {
        Some(c) if !c.is_empty() => PathBuf::from(c),
        _ => driver_dir("sverif-go-cache"),
    }
}

const PYTHON_DRIVER: &str = r#"
import struct
import sys

sys.path.insert(0, sys.argv[1])
sys.modules["pyrmathunitsglue._native_pyo3"] = None  # the ctypes layer over the C library
import pyrmathunitsglue as g


def limbs(n):
    return f"{n >> 64}:{n & (2**64 - 1)}"


def rat(r):
    return f" {limbs(r.num)}/{limbs(r.den)}"


def conv(c):
    return f"{rat(c.ratio)} {c.pi}{rat(c.zero)}"


def fields(u):
    exps = ",".join(map(str, u.exponents))
    return (
        f" {exps} {u.pi} {limbs(u.factor_num)}/{limbs(u.factor_den)}"
        f" {limbs(u.offset_num)}/{limbs(u.offset_den)}"
    )


def string(s):
    return " " + s


def run(suf, op, text, *args):
    try:
        out = getattr(g, op + suf)(*args)
    except g.UnitsGlueError as e:
        print(f"{op}{suf} {e.status & 255}")
        return None
    print(f"{op}{suf} 0{text(out)}")
    return out


def unit_row(suf, f):
    def bits(x):
        return " " + struct.pack(">f" if suf else ">d", x).hex()

    def unit(u):
        return fields(u) + bits(u.value)

    a_text, b_text, v = f[1], f[2], float(f[3])
    a = run(suf, "parse_unit", unit, a_text)
    b = run(suf, "parse_unit", unit, b_text)
    run(suf, "find_unit", unit, a_text)
    run(suf, "find_prefix", lambda p: f" {p.symbol} {p.name} {p.exponent}", a_text)
    run(suf, "convert_text", bits, v, a_text, b_text)
    if a is None or b is None:
        return
    run(suf, "convert", bits, v, a, b)
    run(suf, "factor_value", bits, a)
    run(suf, "conversion", conv, a, b)
    run(suf, "convert_exact", rat, g.Rational(7, 2), a, b)
    run(suf, "product", unit, a, b)
    run(suf, "quotient", unit, a, b)
    run(suf, "power", unit, a, 2)
    run(suf, "root", unit, a, 2)
    run(suf, "symbol_of", string, a)
    run(suf, "format_base", string, a.exponents, bytearray(128))


def signature_row(suf, f):
    def rows(found):
        return f" {len(found)}" + "".join(f" {r.name}:{r.role}" for r in found)

    run(suf, "arguments", rows, *f[1:4])
    row = run(
        suf,
        "find_argument",
        lambda r: f" {r.role} {r.stated} {r.expression}{fields(r.unit)}",
        *f[1:5],
    )
    if row is not None:
        run(suf, "check_argument", conv, row, row.unit)


for line in sys.stdin.buffer.read().decode().split("\n")[:-1]:
    f = line.split("\t")
    for suf in ("", "_f32"):
        (unit_row if f[0] == "U" else signature_row)(suf, f)
"#;

const WASM_DRIVER: &str = r"
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

const glue = await import(pathToFileURL(process.argv[2]).href);
const loaded = await glue.load(readFileSync(process.argv[3]));
const limbs = n => `${BigInt.asIntN(64, n >> 64n)}:${BigInt.asUintN(64, n)}`;
const rat = r => ` ${limbs(r.num)}/${limbs(r.den)}`;
const conv = c => `${rat(c.ratio)} ${c.pi}${rat(c.zero)}`;
const fields = u => ` ${u.exponents.join(',')} ${u.pi} ${limbs(u.factor_num)}/${limbs(u.factor_den)}`
  + ` ${limbs(u.offset_num)}/${limbs(u.offset_den)}`;
const string = s => ` ${s}`;

for (const line of readFileSync(0, 'utf8').split('\n').slice(0, -1)) {
  const f = line.split('\t');
  for (const [suf, api] of [['', loaded.f64], ['_f32', loaded.f32]]) {
    const bits = x => {
      const view = new DataView(new ArrayBuffer(8));
      if (suf) {
        view.setFloat32(0, x);
        return ` ${view.getUint32(0).toString(16).padStart(8, '0')}`;
      }
      view.setFloat64(0, x);
      return ` ${view.getBigUint64(0).toString(16).padStart(16, '0')}`;
    };
    const unit = u => fields(u) + bits(u.value);
    const run = (op, member, text, ...args) => {
      let out;
      try {
        out = api[member](...args);
      } catch (e) {
        if (!(e instanceof glue.UnitsGlueError)) throw e;
        console.log(`${op}${suf} ${e.status & 255}`);
        return undefined;
      }
      console.log(`${op}${suf} 0${text(out)}`);
      return out;
    };
    if (f[0] === 'U') {
      const [, from, to] = f;
      const v = Number(f[3]);
      const a = run('parse_unit', 'parseUnit', unit, from);
      const b = run('parse_unit', 'parseUnit', unit, to);
      run('find_unit', 'findUnit', unit, from);
      run('find_prefix', 'findPrefix', p => ` ${p.symbol} ${p.name} ${p.exponent}`, from);
      run('convert_text', 'convertText', bits, v, from, to);
      if (a === undefined || b === undefined) continue;
      run('convert', 'convert', bits, v, a, b);
      run('factor_value', 'factorValue', bits, a);
      run('conversion', 'conversion', conv, a, b);
      run('convert_exact', 'convertExact', rat, { num: 7n, den: 2n }, a, b);
      run('product', 'product', unit, a, b);
      run('quotient', 'quotient', unit, a, b);
      run('power', 'power', unit, a, 2);
      run('root', 'root', unit, a, 2);
      run('symbol_of', 'symbolOf', string, a);
      run('format_base', 'formatBase', string, [...a.exponents], 128);
    } else {
      const key = f.slice(1, 4);
      run('arguments', 'arguments',
        rows => ` ${rows.length}${rows.map(r => ` ${r.name}:${r.role}`).join('')}`, ...key);
      const row = run('find_argument', 'findArgument',
        r => ` ${r.role} ${r.stated} ${r.expression}${fields(r.unit)}`, ...key, f[4]);
      if (row !== undefined) run('check_argument', 'checkArgument', conv, row, row.unit);
    }
  }
}
";

const GO_DRIVER: &str = r#"
package main

import (
	"bufio"
	"errors"
	"fmt"
	"math"
	"math/big"
	"os"
	"strconv"
	"strings"

	g "ricemath.com/units-glue"
)

func is[E error](err error) bool {
	var target E
	return errors.As(err, &target)
}

func code(err error) int {
	switch {
	case is[*g.InvalidInputError](err):
		return 1
	case is[*g.SyntaxError](err):
		return 2
	case is[*g.UnknownUnitError](err):
		return 3
	case is[*g.PrefixNotAllowedError](err):
		return 4
	case is[*g.AffineInCompoundError](err):
		return 5
	case is[*g.DimensionMismatchError](err):
		return 6
	case is[*g.NoValueError](err):
		return 7
	}
	return 10
}

func line(name string, text string, err error) {
	if err != nil {
		fmt.Printf("%s %d\n", name, code(err))
		return
	}
	fmt.Printf("%s 0%s\n", name, text)
}

func limbs(n *big.Int) string {
	hi := new(big.Int).Rsh(n, 64)
	lo := new(big.Int).And(n, new(big.Int).SetUint64(math.MaxUint64))
	return hi.String() + ":" + lo.String()
}

func rat(r g.Rational) string { return " " + limbs(r.Numer()) + "/" + limbs(r.Denom()) }

func conv(c g.Conversion) string {
	return fmt.Sprintf("%s %d%s", rat(c.Ratio()), c.Pi(), rat(c.Zero()))
}

func bits[T g.Float](x T) string {
	switch v := any(x).(type) {
	case float32:
		return fmt.Sprintf(" %08x", math.Float32bits(v))
	default:
		return fmt.Sprintf(" %016x", math.Float64bits(float64(x)))
	}
}

func fields(u g.Unit) string {
	exps := make([]string, 0, 7)
	for _, e := range u.Dimension().Exponents {
		exps = append(exps, strconv.Itoa(int(e)))
	}
	return fmt.Sprintf(" %s %d%s%s", strings.Join(exps, ","), u.Pi(), rat(u.Factor()), rat(u.Offset()))
}

// unit checks the stored float64 value and prints the factor of the linear part in T.
func unit[T g.Float](name string, u g.Unit, err error) {
	if err != nil {
		line(name, "", err)
		return
	}
	linear, err := g.NewUnit(u.Dimension(), u.Factor(), u.Pi())
	if err != nil {
		panic(err)
	}
	wide, err := g.FactorValue[float64](&linear)
	if err != nil || wide != u.Value() {
		fmt.Println(name, "BAD-VALUE")
		return
	}
	value, err := g.FactorValue[T](&linear)
	if err != nil {
		panic(err)
	}
	line(name, fields(u)+bits(value), nil)
}

func unitRow[T g.Float](s, from, to string, v T) {
	a, errA := g.ParseUnit(from)
	unit[T]("parse_unit"+s, a, errA)
	b, errB := g.ParseUnit(to)
	unit[T]("parse_unit"+s, b, errB)
	found, err := g.FindUnit(from)
	unit[T]("find_unit"+s, found, err)
	prefix, err := g.FindPrefix(from)
	text := ""
	if err == nil {
		text = fmt.Sprintf(" %s %s %d", prefix.Symbol, prefix.Name, prefix.Exponent)
	}
	line("find_prefix"+s, text, err)
	y, err := g.ConvertText(v, from, to)
	line("convert_text"+s, bits(y), err)
	if errA != nil || errB != nil {
		return
	}
	y, err = g.Convert(v, &a, &b)
	line("convert"+s, bits(y), err)
	y, err = g.FactorValue[T](&a)
	line("factor_value"+s, bits(y), err)
	c, err := g.NewConversion(&a, &b)
	line("conversion"+s, conv(c), err)
	half, err := g.NewRational(big.NewInt(7), big.NewInt(2))
	if err != nil {
		panic(err)
	}
	r, err := g.ConvertExact(half, &a, &b)
	line("convert_exact"+s, rat(r), err)
	u, err := g.Product(&a, &b)
	unit[T]("product"+s, u, err)
	u, err = g.Quotient(&a, &b)
	unit[T]("quotient"+s, u, err)
	u, err = g.Power(&a, 2)
	unit[T]("power"+s, u, err)
	u, err = g.Root(&a, 2)
	unit[T]("root"+s, u, err)
	symbol, err := g.SymbolOf(&a)
	line("symbol_of"+s, " "+symbol, err)
	base, err := g.FormatBase(a.Dimension(), make([]byte, 128))
	line("format_base"+s, " "+base, err)
}

func signatureRow(s string, f []string) {
	rows, err := g.Arguments(f[1], f[2], f[3])
	text := fmt.Sprintf(" %d", len(rows))
	for _, r := range rows {
		text += fmt.Sprintf(" %s:%d", r.Name, int(r.Role))
	}
	line("arguments"+s, text, err)
	row, err := g.FindArgument(f[1], f[2], f[3], f[4])
	if err != nil {
		line("find_argument"+s, "", err)
		return
	}
	text = fmt.Sprintf(" %d %s %s%s", int(row.Role), row.Stated, row.Expression, fields(row.Unit))
	line("find_argument"+s, text, nil)
	c, err := g.CheckArgument(row, &row.Unit)
	line("check_argument"+s, conv(c), err)
}

func exact(text string) {
	n, ok := new(big.Int).SetString(text, 10)
	if !ok {
		panic(text)
	}
	metre, err := g.ParseUnit("m")
	if err != nil {
		panic(err)
	}
	r, err := g.RationalFromInt(n)
	if err == nil {
		r, err = g.ConvertExact(r, &metre, &metre)
	}
	line("exact", rat(r), err)
}

func main() {
	input := bufio.NewScanner(os.Stdin)
	for input.Scan() {
		f := strings.Split(input.Text(), "\t")
		switch f[0] {
		case "U":
			v, err := strconv.ParseFloat(f[3], 64)
			if err != nil {
				panic(err)
			}
			unitRow("", f[1], f[2], v)
			unitRow("_f32", f[1], f[2], float32(v))
		case "S":
			signatureRow("", f)
			signatureRow("_f32", f)
		case "X":
			exact(f[1])
		}
	}
}
"#;

// ---- Fix R3-1: core boundary proofs (D3.3, D3.6, D3.7, D3.9, D3.10). ----
// Expected values come from `Frac` (own gcd, checked u128; no code shared with `Fraction`), exact
// powers of two and one host rounding, never from the code under test.

use ricemath_units_glue::Unit;

const AFFINE: &str = "an affine unit (degC, degF) cannot enter a product, quotient, power or root";
const TOO_LARGE: &str = "an exact result does not fit in its integer type";
const NOT_NORMAL: &str = "the result is not a finite normal value of the type";
const PI_UNIT: &str = "the power of pi of the unit is larger than 4";
const NOT_EXACT: &str = "the root of the unit is not exact";

const fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

const fn bad(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Independent exact fraction: reduced, positive denominator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Frac {
    n: i128,
    d: i128,
}

const fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

impl Frac {
    /// Reduce a sign and two magnitudes; None when a reduced part leaves i128.
    fn make(negative: bool, a: u128, b: u128) -> Option<Self> {
        let g = gcd(a, b).max(1);
        let n = i128::try_from(a / g).ok()?;
        let d = i128::try_from(b / g).ok()?;
        Some(Self {
            n: if negative { -n } else { n },
            d,
        })
    }
    const fn of(x: Fraction) -> Self {
        Self {
            n: x.numer(),
            d: x.denom(),
        }
    }
    fn mul(self, o: Self) -> Option<Self> {
        let g1 = gcd(self.n.unsigned_abs(), o.d.unsigned_abs()).max(1);
        let g2 = gcd(o.n.unsigned_abs(), self.d.unsigned_abs()).max(1);
        let a = (self.n.unsigned_abs() / g1).checked_mul(o.n.unsigned_abs() / g2)?;
        let b = (self.d.unsigned_abs() / g2).checked_mul(o.d.unsigned_abs() / g1)?;
        Self::make((self.n < 0) != (o.n < 0), a, b)
    }
    const fn inv(self) -> Self {
        Self {
            n: self.d * self.n.signum(),
            d: self.n.abs(),
        }
    }
    fn pow(self, k: i32) -> Option<Self> {
        let base = if k < 0 { self.inv() } else { self };
        let e = k.unsigned_abs();
        let a = base.n.unsigned_abs().checked_pow(e)?;
        let b = base.d.unsigned_abs().checked_pow(e)?;
        Self::make(base.n < 0 && e % 2 == 1, a, b)
    }
    fn rational(self) -> Fraction {
        r(self.n, self.d)
    }
}

fn dimless(factor: Fraction, pi: i32) -> Unit {
    Unit::new(Dimension::new(0, 0, 0, 0, 0, 0, 0), factor, pi).unwrap()
}

/// The unit with factor a / (b * 2^k) (near the smallest normal f32), its f64 value (one division,
/// then an exact power of two), and its f32 value when it is not below 2^-126.
fn boundary_unit(a: i32, b: i32, k: i32) -> (Unit, f64, Option<f32>) {
    let u = dimless(r(i128::from(a), i128::from(b) << k), 0);
    let x64 = f64::from(a) / f64::from(b) * 2f64.powi(-k);
    let normal = (i128::from(a) << (126 - k)) >= i128::from(b);
    // a and b are below 2^24: two exact 16-bit halves give them exactly in f32.
    let exact32 = |x: i32| {
        let half = |h: i32| f32::from(u16::try_from(h).unwrap());
        half(x >> 16) * 65536.0 + half(x & 0xFFFF)
    };
    let x32 = normal.then(|| exact32(a) / exact32(b) * 2f32.powi(-k));
    (u, x64, x32)
}

fn unit3(s: &str) -> Unit {
    parse_unit(s).unwrap()
}

/// Every float path (`factor_value`, convert, converter, `convert_slice`) from `u` to `Unit::ONE`.
fn float_paths<T: Float>(u: &Unit) -> [Result<u64, Error>; 4] {
    let one = Unit::ONE;
    let mut s = [T::ONE];
    let b = |x: T| x.to_f64().to_bits();
    [
        factor_value::<T>(u).map(b),
        convert(T::ONE, u, &one).map(b),
        converter::<T>(u, &one).and_then(|c| c.apply(T::ONE).map(b)),
        convert_slice(&mut s, u, &one).map(|()| b(s[0])),
    ]
}

#[test]
fn r3_d3_3_normal_boundary_neighbor_sweep() {
    // Given fresh factors a / (b * 2^k) on both sides of 2^-126, on every float path.
    let pairs = [1_i32, 3, 5, 7, 255, 257, (1 << 20) + 1].map(|b| [(1, b), (2, b)]);
    for (a, b) in pairs.into_iter().flatten() {
        // k = 126 - floor(log2 b): a = 1 lands just below 2^-126 (or on it), a = 2 just above.
        let k = 126 - i32::try_from(b.ilog2()).unwrap();
        let (u, x64, x32) = boundary_unit(a, b, k);
        for y in float_paths::<f64>(&u) {
            assert_eq!(y, Ok(x64.to_bits()), "f64 {a}/({b}*2^{k})");
        }
        let want = x32
            .map(|x| f64::from(x).to_bits())
            .ok_or(no_value(NOT_NORMAL));
        for y in float_paths::<f32>(&u) {
            assert_eq!(y, want, "f32 {a}/({b}*2^{k})");
        }
    }
    // Given a pi power that moves a normal f32 factor across the limit: 2^-120 * pi^p.
    for p in -4..=4 {
        let u = dimless(r(1, 1 << 120), p);
        let exact = 2f64.powi(-120) * core::f64::consts::PI.powi(p);
        let y = factor_value::<f64>(&u).unwrap();
        let tol = 4.0 * f64::EPSILON * exact;
        assert!((y - exact).abs() <= tol, "f64 pi {p}");
        let below = exact < f64::from(f32::MIN_POSITIVE);
        assert_eq!(below, p == -4, "oracle side of pi {p}");
        for y in float_paths::<f32>(&u) {
            if below {
                assert_eq!(y, Err(no_value(NOT_NORMAL)), "f32 pi {p}");
            } else {
                let y = f64::from_bits(y.unwrap());
                let tol = 4.0 * f64::from(f32::EPSILON) * exact;
                assert!((y - exact).abs() <= tol, "f32 pi {p}");
            }
        }
    }
}

fn binary_cell(op: &str, a: &str, b: &str) {
    let (ua, ub) = (unit3(a), unit3(b));
    let got = [product, quotient][usize::from(op != "product")](&ua, &ub);
    if ua.is_affine() {
        assert_eq!(got.unwrap_err(), bad("a", AFFINE), "{op} {a} {b}");
        return;
    }
    if ub.is_affine() {
        assert_eq!(got.unwrap_err(), bad("b", AFFINE), "{op} {a} {b}");
        return;
    }
    let (fb, db) = if op == "product" {
        (Frac::of(ub.factor()), ub.dimension())
    } else {
        (
            Frac::of(ub.factor()).inv(),
            ub.dimension().powi(-1).unwrap(),
        )
    };
    let u = got.unwrap();
    let want = Frac::of(ua.factor()).mul(fb).unwrap();
    assert_eq!(u.factor(), want.rational(), "{op} {a} {b}");
    assert_eq!(u.dimension(), ua.dimension().mul(db).unwrap());
    assert_eq!((u.pi(), u.is_affine()), (0, false));
}

#[test]
fn r3_d3_6_operand_name_matrix() {
    let names = ["m", "ft", "delta_degC", "delta_degF", "degC", "degF", "K"];
    for a in names {
        for b in names {
            binary_cell("product", a, b);
            binary_cell("quotient", a, b);
        }
        let u = unit3(a);
        for n in [i32::MIN, -1, 0, 1, 2] {
            if u.is_affine() {
                assert_eq!(power(&u, 2).unwrap_err(), bad("u", AFFINE), "power {a}");
                assert_eq!(root(&u, n).unwrap_err(), bad("u", AFFINE), "root {a} {n}");
                continue;
            }
            let got = root(&power(&u, 2).unwrap(), n);
            if n < 1 {
                let want = bad("n", "must be 1 or greater");
                assert_eq!(got.unwrap_err(), want, "{a} {n}");
            } else if n == 2 {
                assert_eq!(got.unwrap(), u, "root {a} 2");
            }
        }
    }
    // text: the byte position of the affine symbol in each compound location
    let texts = [
        ("degC*m", 0),
        ("m*degF", 2),
        ("m/degC", 2),
        ("degF/s", 0),
        ("kg*m/degC", 5),
    ];
    for (text, position) in texts {
        let e = parse_unit(text).unwrap_err();
        assert_eq!(e, Error::AffineInCompound { position }, "{text}");
    }
    assert!(parse_unit("degC").unwrap().is_affine());
    assert!(!parse_unit("delta_degC*m").unwrap().is_affine());
}

fn power_sweep(s: &str) {
    let u = unit3(s);
    for k in -14..=14 {
        match Frac::of(u.factor()).pow(k) {
            Some(f) => assert_eq!(power(&u, k).unwrap().factor(), f.rational(), "{s}^{k}"),
            None => assert_eq!(power(&u, k).unwrap_err(), no_value(TOO_LARGE), "{s}^{k}"),
        }
    }
}

fn pair_cell(a: &str, b: &str) {
    let (ua, ub) = (unit3(a), unit3(b));
    let (fa, fb) = (Frac::of(ua.factor()), Frac::of(ub.factor()));
    match fa.mul(fb) {
        Some(f) => assert_eq!(product(&ua, &ub).unwrap().factor(), f.rational()),
        None => assert_eq!(product(&ua, &ub).unwrap_err(), no_value(TOO_LARGE)),
    }
    if let Some(f) = fa.mul(fb.inv()) {
        let c = conversion(&ua, &ub).unwrap();
        assert_eq!(
            (c.ratio(), c.pi(), c.zero()),
            (f.rational(), 0, Fraction::ZERO)
        );
        assert_eq!(quotient(&ua, &ub).unwrap().factor(), f.rational());
    } else {
        assert_eq!(conversion(&ua, &ub).unwrap_err(), no_value(TOO_LARGE));
        assert_eq!(quotient(&ua, &ub).unwrap_err(), no_value(TOO_LARGE));
        assert_eq!(convert(1.0, &ua, &ub).unwrap_err(), no_value(TOO_LARGE));
        let e = convert_exact(Fraction::ONE, &ua, &ub).unwrap_err();
        assert_eq!(e, no_value(TOO_LARGE));
    }
}

#[test]
fn r3_d3_7_i128_boundaries_against_fraction() {
    assert_eq!(r(i128::MAX, 1).numer(), i128::MAX);
    let e = rational::from_int(i128::MIN).unwrap_err();
    assert_eq!(e, no_value(TOO_LARGE));
    let (p63, p64) = (r(1_i128 << 63, 1), r(1_i128 << 64, 1));
    assert_eq!(rational::mul(p63, p63).unwrap(), r(1 << 126, 1));
    assert!(Frac::of(p64).mul(Frac::of(p63)).is_none());
    assert_eq!(rational::mul(p64, p63).unwrap_err(), no_value(TOO_LARGE));
    for s in ["g", "Qm", "qm", "mi", "ft", "in", "gal", "lb"] {
        power_sweep(s);
    }
    // The named regimes: Qm squared, g^13 and Qm to qm.
    let (big, small, g) = (unit3("Qm"), unit3("qm"), unit3("g"));
    assert!(Frac::of(big.factor()).pow(2).is_none());
    assert_eq!(power(&big, 2).unwrap_err(), no_value(TOO_LARGE));
    assert!(Frac::of(g.factor()).pow(13).is_none() && Frac::of(g.factor()).pow(12).is_some());
    assert_eq!(power(&g, 13).unwrap_err(), no_value(TOO_LARGE));
    let (fbig, fsmall) = (Frac::of(big.factor()), Frac::of(small.factor()));
    assert!(fbig.mul(fsmall.inv()).is_none());
    let set = ["Qm", "qm", "Gm", "nm", "m", "ft", "mi"];
    for a in set {
        for b in set {
            pair_cell(a, b);
        }
    }
    assert_eq!(conversion(&big, &small).unwrap_err(), no_value(TOO_LARGE));
}

#[test]
fn r3_d3_9_dimension_exponent_and_conversion_pi() {
    let kg = unit3("kg");
    let at = |e: i32| Unit::new(Dimension::new(e, 0, 0, 0, 0, 0, 0), Fraction::ONE, 0).unwrap();
    let (top, bottom) = (at(i32::MAX), at(i32::MIN));
    assert_eq!(product(&top, &kg).unwrap_err(), no_value(TOO_LARGE));
    assert_eq!(quotient(&bottom, &kg).unwrap_err(), no_value(TOO_LARGE));
    assert_eq!(power(&top, 2).unwrap_err(), no_value(TOO_LARGE));
    assert_eq!(power(&bottom, -1).unwrap_err(), no_value(TOO_LARGE));
    assert_eq!(product(&at(i32::MAX - 1), &kg).unwrap(), top);
    assert_eq!(quotient(&at(i32::MIN + 1), &kg).unwrap(), bottom);
    assert_eq!(power(&top, -1).unwrap(), at(-i32::MAX));
    assert_eq!(power(&top, 1).unwrap(), top);
    // Unit pi: deg^k for |k| <= 4 has pi k; |k| = 5 is NoValue, also through product and quotient.
    let deg = unit3("deg");
    let fdeg = Frac::of(deg.factor());
    for k in -5..=5 {
        let got = power(&deg, k);
        if k.abs() <= 4 {
            let u = got.unwrap();
            assert_eq!((u.factor(), u.pi()), (fdeg.pow(k).unwrap().rational(), k));
        } else {
            assert_eq!(got.unwrap_err(), no_value(PI_UNIT), "deg^{k}");
        }
    }
    let (d4, dm4) = (power(&deg, 4).unwrap(), power(&deg, -4).unwrap());
    assert_eq!(product(&d4, &deg).unwrap_err(), no_value(PI_UNIT));
    assert_eq!(quotient(&dm4, &deg).unwrap_err(), no_value(PI_UNIT));
    // Conversion pi from -8 to 8: exact fields, convert in both types, convert_exact refuses pi.
    for a in -4..=4 {
        for b in -4..=4 {
            deg_pi_cell(&deg, fdeg, a, b);
        }
    }
}

/// One conversion between deg^a and deg^b: pi a - b in -8..=8.
fn deg_pi_cell(deg: &Unit, fdeg: Frac, a: i32, b: i32) {
    let (ua, ub) = (power(deg, a).unwrap(), power(deg, b).unwrap());
    let c = conversion(&ua, &ub).unwrap();
    let (fa, fb) = (fdeg.pow(a).unwrap(), fdeg.pow(b).unwrap());
    let ratio = fa.mul(fb.inv()).unwrap();
    assert_eq!(
        (c.ratio(), c.pi(), c.zero()),
        (ratio.rational(), a - b, Fraction::ZERO)
    );
    let exact = 180f64.powi(b - a) * core::f64::consts::PI.powi(a - b);
    let y = convert(1.0_f64, &ua, &ub).unwrap();
    assert!((y - exact).abs() <= 16.0 * f64::EPSILON * exact, "{a} {b}");
    let y = f64::from(convert(1.0_f32, &ua, &ub).unwrap());
    assert!((y - exact).abs() <= 16.0 * f64::from(f32::EPSILON) * exact);
    let e = convert_exact(Fraction::ONE, &ua, &ub);
    if a == b {
        assert_eq!(e.unwrap(), Fraction::ONE);
    } else {
        let reason = "the conversion contains a nonzero power of pi";
        assert_eq!(e.unwrap_err(), no_value(reason));
    }
}

#[test]
fn r3_d3_10_root_pi_obstruction() {
    // Factor 1 and dimension 0: only pi can block the root.
    let blocked = [(1, 2), (3, 2), (-1, 2), (4, 3), (-3, 4)].map(|(p, n)| (p, n, None));
    let open = [
        (2, 2, 1),
        (4, 2, 2),
        (-4, 4, -1),
        (-4, 2, -2),
        (3, 3, 1),
        (0, 7, 0),
    ];
    for (pi, n, want) in blocked
        .into_iter()
        .chain(open.map(|(p, n, q)| (p, n, Some(q))))
    {
        let got = root(&dimless(Fraction::ONE, pi), n);
        match want {
            Some(p) => assert_eq!(got.unwrap(), dimless(Fraction::ONE, p), "pi {pi} n {n}"),
            None => assert_eq!(got.unwrap_err(), bad("u", NOT_EXACT), "pi {pi} n {n}"),
        }
    }
    let deg = unit3("deg");
    assert_eq!(root(&power(&deg, 2).unwrap(), 2).unwrap(), deg);
    assert_eq!(root(&power(&deg, 4).unwrap(), 4).unwrap(), deg);
    let e = root(&power(&deg, 3).unwrap(), 2).unwrap_err();
    assert_eq!(e, bad("u", NOT_EXACT));
    // The gallon: dimension l^3 divides by 3, the factor parts have no exact cube root.
    let gal = unit3("gal");
    let f = Frac::of(gal.factor());
    let cube = |x: i128| {
        (1..=x)
            .find(|c| c * c * c >= x)
            .is_some_and(|c| c * c * c == x)
    };
    assert!(!(cube(f.n) && cube(f.d)));
    assert_eq!(root(&gal, 3).unwrap_err(), bad("u", NOT_EXACT));
    assert_eq!(root(&power(&gal, 3).unwrap(), 3).unwrap(), gal);
}

/// The second column of the report row `| <item> |` in the section that starts at `head`.
fn r3_3_row<'a>(report: &'a str, head: &str, item: &str) -> &'a str {
    let section = report.split_once(head).unwrap().1;
    let section = section.split("\n### ").next().unwrap();
    let prefix = format!("| {item} |");
    let rows: Vec<_> = section.lines().filter(|l| l.starts_with(&prefix)).collect();
    assert_eq!(rows.len(), 1, "{head}: {item}");
    rows[0].split('|').nth(2).unwrap().trim()
}

/// A row is a file that holds `call`, or a gap that names a test file that holds `stem`.
fn r3_3_check_row(row: &str, call: &str, stem: &str) {
    let read = |path: &str| {
        std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    };
    if let Some(gap) = row.strip_prefix("gap: ") {
        let file = gap.rsplit("exercised by ").next().unwrap();
        assert!(gap.contains("exercised by "), "{row}");
        assert!(read(file).contains(stem), "{stem} not in {file}");
    } else {
        assert!(read(row).contains(call), "{call} not in {row}");
    }
}

#[test]
fn r3_3_c_and_go_items_map_to_example_or_gap() {
    // Given each public C and Go item, when the documentation is audited, then the report maps it
    // to a compiling example that calls it or to a named gap with the test file that exercises it.
    let report = include_str!("../docs/sverif/report.md");
    let header = include_str!("../capi/include/ricemath_unitsglue.h");
    let mut names: Vec<&str> = header
        .match_indices("rm_unitsglue_")
        .filter_map(|(i, _)| {
            let rest = &header[i..];
            let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))?;
            rest[end..].starts_with('(').then(|| &rest[..end])
        })
        .collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(
        names.len(),
        52,
        "17 pairs, six helpers, ten statistics functions and two table functions"
    );
    for name in names {
        let row = r3_3_row(report, "### C public-item example map", name);
        let stem = name
            .trim_start_matches("rm_unitsglue_")
            .trim_end_matches("_f32");
        r3_3_check_row(row, &format!("{name}("), stem);
    }
    let go_docs = include_str!("../docs/go.md");
    for item in [
        "Product",
        "Quotient",
        "Power",
        "Root",
        "FactorValue",
        "NewConversion",
        "Convert",
        "ConvertExact",
        "FindUnit",
        "FindPrefix",
        "FormatBase",
        "SymbolOf",
        "ParseUnit",
        "ConvertText",
        "Arguments",
        "FindArgument",
        "CheckArgument",
    ] {
        assert!(go_docs.contains(item), "docs/go.md does not name {item}");
        let row = r3_3_row(report, "### Go public-item example map", item);
        r3_3_check_row(row, &format!("unitsglue.{item}"), item);
    }
}

fn r3_3_check_tolerances(text: &str) -> usize {
    let mut n = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
    {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 8, "{line}");
        if f[3] != "-" {
            assert_eq!(f[6], "-", "error row has a tolerance: {line}");
            continue;
        }
        let pi = if f[0] == "factor_value" {
            unit_of(f[2]).pi()
        } else {
            let (a, b) = f[2].split_once(',').unwrap();
            let parse = |s: &str| {
                if f[0] == "convert_text" {
                    parse_unit(s).unwrap()
                } else {
                    unit_of(s)
                }
            };
            conversion(&parse(a), &parse(b)).unwrap().pi()
        };
        let want = match (f[0], pi != 0) {
            ("factor_value", false) => 0.5,
            ("factor_value", true) => 2.0,
            ("convert" | "converter" | "convert_slice" | "convert_text", false) => 4.0,
            ("convert" | "converter" | "convert_slice" | "convert_text", true) => 8.0,
            _ => panic!("unknown function {line}"),
        };
        let k: f64 = f[6].parse().unwrap();
        assert!(
            k.to_bits() == f64::to_bits(want),
            "row k {k} is not the spec bound {want}: {line}"
        );
        n += 1;
    }
    n
}

#[test]
fn r3_3_fixture_row_tolerance_matches_spec_bound() {
    // Given the float fixture rows, when their tolerances are read, then each k is the spec bound
    // of its function (no larger margin), error rows have none and exact rows have no k column.
    let f64_rows = r3_3_check_tolerances(include_str!("fixtures/values.tsv"));
    let f32_rows = r3_3_check_tolerances(include_str!("fixtures/values_f32.tsv"));
    assert!(f64_rows > 900 && f32_rows > 900, "{f64_rows} {f32_rows}");
    let exact = include_str!("fixtures/exact.tsv");
    let header = exact.lines().find(|l| l.starts_with("function\t")).unwrap();
    assert_eq!(header, "function\targs\terror\tvalue\tx");
}

#[test]
fn repaired_range_and_precision_documentation() {
    // Given the two range gaps and C precision gap, when read, then their limits are explicit.
    let prefix = include_str!("../src/table.rs");
    assert!(prefix.contains("not validated against"));
    let float = include_str!("../src/float.rs");
    assert!(float.contains("at or above `2^MANTISSA_DIGITS`"));
    let c = include_str!("../docs/c-api.md");
    for phrase in [
        "staged rounding",
        "ties to even",
        "cached `double`",
        "source unit",
    ] {
        assert!(c.contains(phrase), "missing C precision policy: {phrase}");
    }
}

#[test]
fn repaired_binding_item_checklists() {
    // Given all scalar binding items, when audited, then each has a units checklist entry.
    for page in ["perl", "matlab", "excel", "excel-xll"] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("docs/{page}.md"));
        let text = std::fs::read_to_string(path).unwrap();
        let (_, checklist) = text.split_once("**Item units checklist**").unwrap();
        for name in [
            "product",
            "quotient",
            "power",
            "root",
            "factor_value",
            "conversion",
            "convert",
            "convert_exact",
            "format_base",
            "symbol_of",
            "find_unit",
            "find_prefix",
            "parse_unit",
            "convert_text",
            "arguments",
            "find_argument",
            "check_argument",
        ] {
            let name = if page.starts_with("excel") {
                name.to_uppercase()
            } else {
                name.to_string()
            };
            assert!(checklist.contains(&format!("`{name}`")), "{page}: {name}");
        }
    }
}

#[test]
fn repaired_c_and_go_examples_have_no_gaps() {
    // Given the audited example maps, when inspected, then every entry is a compiling example.
    let report = include_str!("../docs/sverif/report.md");
    for heading in [
        "### C public-item example map",
        "### Go public-item example map",
    ] {
        let (_, section) = report.split_once(heading).unwrap();
        let section = section.split("\n### ").next().unwrap();
        assert!(!section.contains("| gap:"), "{heading} still has a gap");
    }
}

#[test]
fn repaired_core_item_examples() {
    // Given the named core example gaps, when reading item docs, then executable examples exist.
    for (file, declarations) in [
        (
            "dimension.rs",
            vec![
                "pub struct Dimension",
                "pub const BASE_COUNT",
                "pub const BASE_UNITS",
            ],
        ),
        (
            "unit.rs",
            vec![
                "pub struct Unit",
                "pub struct Conversion",
                "pub const MAX_UNIT_PI",
            ],
        ),
        (
            "table.rs",
            vec![
                "pub enum Kind",
                "pub enum Role",
                "pub struct UnitDef",
                "pub struct Prefix",
                "pub struct Argument",
            ],
        ),
        ("error.rs", vec!["pub enum Error"]),
        (
            "float.rs",
            vec!["pub trait Float", "pub const MAX_PI_POWER"],
        ),
        ("batch.rs", vec!["pub struct Converter"]),
        (
            "lib.rs",
            vec![
                "pub const VERSION",
                "pub use generated::signatures::ARGUMENTS",
                "pub use generated::units",
            ],
        ),
        ("rational.rs", vec!["pub use num_core::Fraction"]),
    ] {
        let source =
            std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(file))
                .unwrap();
        for declaration in declarations {
            let (before, _) = source.split_once(&format!("\n{declaration}")).unwrap();
            let docs = before.rsplit("\n\n").next().unwrap();
            assert!(docs.contains("/// # Examples"), "{file}: {declaration}");
            assert!(docs.contains("/// ```"), "{file}: {declaration}");
        }
    }
}

#[test]
fn repaired_followups_cover_every_open_statement() {
    // Given the open/skipped report statements, when followups are read, then each has a disposition.
    let text = include_str!("../docs/sverif/followups.md");
    let (_, repairs) = text
        .split_once("## Repair dispositions for the open findings")
        .unwrap();
    for id in [
        "D6.1", "D6.2", "D6.3", "D6.4", "D6.5", "D6.6", "D1.13", "D7.7",
    ] {
        let rows: Vec<_> = repairs
            .lines()
            .filter(|line| line.starts_with('|') && line.contains(id))
            .collect();
        assert!(!rows.is_empty(), "missing {id}");
        for row in rows {
            assert!(
                row.contains("repaired:")
                    || row.contains("cannot be closed")
                    || row.contains("factory must run"),
                "no disposition: {id}"
            );
        }
    }
}

#[test]
fn final_recheck_grade_matches_open_findings() {
    // Given graded findings, when the report footer is read, then its grade is their minimum.
    let report = include_str!("../docs/sverif/report.md");
    let (_, findings) = report.split_once("## Findings (recheck 5)").unwrap();
    let findings = findings.split("\n## ").next().unwrap();
    let mut lowest = 0;
    let grades = ["A", "B", "C", "D", "F"];
    for row in findings.lines().filter(|line| line.starts_with("| F") || line.starts_with("| L")) {
        let fields: Vec<_> = row.split('|').map(str::trim).collect();
        if fields[1] == "Finding" {
            continue;
        }
        assert!(fields.len() >= 7);
        if ["OPEN", "LIMIT"].contains(&fields[3]) {
            lowest = lowest.max(grades.iter().position(|grade| *grade == fields[2]).unwrap());
        } else {
            assert_eq!(fields[3], "CLOSED");
            assert!(!fields[5].is_empty());
        }
    }
    let footer: Vec<_> = report.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(footer.len(), 4);
    assert_eq!(footer[0], "SVERIF:");
    assert_eq!(footer[1], grades[lowest]);
    assert_eq!(footer[2], "2026-12-31");
    assert_eq!(footer[3], "18efdfab54704e87a3c3e2317a3fc762fe4790eb");
}
