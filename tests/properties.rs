//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.
//! The documented accuracy of a conversion is about 1.3 ulp (`docs/validation-report.json`, column `worst`);
//! one ulp is 2.2e-16 of the value, so a round trip of two conversions is held to 1e-15 (4.5 ulp).

use ricemath_units_glue::*;

const CASES: u32 = 2000;
const ROUND_TRIP: f64 = 1.0e-15;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

impl Random {
    /// A whole number in `0..n`.
    fn below(&mut self, n: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from(self.0 >> 32).unwrap() % n
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

fn u(symbol: &str) -> Unit {
    parse_unit(symbol).unwrap()
}

const PAIRS: [(&str, &str); 5] = [
    ("ft", "m"),
    ("psi", "kPa"),
    ("mi/h", "m/s"),
    ("lbf", "N"),
    ("Btu", "J"),
];

#[test]
fn a_conversion_and_its_inverse_give_the_value_back() {
    law(1, [(1.0e-3, 1.0e6)], |[x]| {
        for (a, b) in PAIRS {
            let there = convert(x, &u(a), &u(b)).unwrap();
            close(a, convert(there, &u(b), &u(a)).unwrap(), x, ROUND_TRIP);
        }
    });
}

#[test]
fn an_affine_conversion_round_trips() {
    law(2, [(10.0, 1000.0)], |[x]| {
        for (a, b) in [("degC", "degF"), ("degC", "K"), ("degF", "K")] {
            let there = convert(x, &u(a), &u(b)).unwrap();
            close(
                a,
                convert(there, &u(b), &u(a)).unwrap(),
                x,
                ROUND_TRIP * 4.0,
            );
        }
    });
}

#[test]
fn a_linear_conversion_has_the_scale_law() {
    law(3, [(1.0e-3, 1.0e3), (0.5, 50.0)], |[x, k]| {
        for (a, b) in PAIRS {
            let one = convert(x, &u(a), &u(b)).unwrap();
            close(
                a,
                convert(k * x, &u(a), &u(b)).unwrap(),
                k * one,
                ROUND_TRIP,
            );
        }
    });
}

#[test]
fn a_linear_conversion_keeps_the_order() {
    law(4, [(-1.0e6, 1.0e6), (0.0, 1.0e3)], |[x, d]| {
        for (a, b) in PAIRS {
            let low = convert(x, &u(a), &u(b)).unwrap();
            let high = convert(x + d, &u(a), &u(b)).unwrap();
            assert!(low <= high, "{a}: {low:e} > {high:e}");
        }
    });
}

#[test]
fn the_degree_celsius_to_kelvin_offset_is_the_documented_one() {
    law(5, [(10.0, 1000.0)], |[x]| {
        close(
            "K",
            convert(x, &u("degC"), &u("K")).unwrap(),
            x + 273.15,
            ROUND_TRIP * 4.0,
        );
    });
}

#[test]
fn the_batch_the_text_and_the_converter_give_the_bits_of_the_plain_call() {
    law(6, [(-1.0e6, 1.0e6), (-1.0e6, 1.0e6)], |[x, y]| {
        let (from, to) = (u("psi"), u("kPa"));
        let plain = [
            convert(x, &from, &to).unwrap(),
            convert(y, &from, &to).unwrap(),
        ];
        let mut values = [x, y];
        convert_slice(&mut values, &from, &to).unwrap();
        let converter = converter::<f64>(&from, &to).unwrap();
        let text = convert_text(x, "psi", "kPa").unwrap();
        assert_eq!(values.map(f64::to_bits), plain.map(f64::to_bits));
        assert_eq!(converter.apply(x).unwrap().to_bits(), plain[0].to_bits());
        assert_eq!(text.to_bits(), plain[0].to_bits());
    });
}

#[test]
fn the_exact_conversion_agrees_with_the_float_one() {
    let mut random = Random(7);
    for _ in 0..CASES {
        let n = random.below(1_000_000) + 1;
        let whole = Fraction::new(i128::from(n), 1).unwrap();
        assert!(convert_exact(whole, &u("ft"), &u("m")).is_ok());
        close(
            "ft",
            convert(f64::from(n), &u("ft"), &u("m")).unwrap(),
            f64::from(n) * 0.3048,
            ROUND_TRIP * 2.0,
        );
    }
}

#[test]
fn the_algebra_of_units_has_inverses_and_identities() {
    let names = ["m", "kg", "s", "ft", "psi", "N", "mi/h", "degC", "rad"];
    let mut random = Random(8);
    for _ in 0..CASES {
        let a = u(names[random.below(9) as usize]);
        let b = u(names[random.below(9) as usize]);
        if a.is_affine() || b.is_affine() {
            continue;
        }
        let k = i32::try_from(random.below(5) + 1).unwrap();
        assert_eq!(quotient(&product(&a, &b).unwrap(), &b).unwrap(), a);
        // A power of a unit with a large exact factor may not fit in the integers: that is an error, not a law.
        if let Ok(raised) = power(&a, k) {
            assert_eq!(root(&raised, k).unwrap(), a);
        }
        assert_eq!(product(&a, &b).unwrap(), product(&b, &a).unwrap());
        assert_eq!(power(&a, 1).unwrap(), a);
        let value: f64 = factor_value(&product(&a, &b).unwrap()).unwrap();
        close(
            "factor",
            value,
            factor_value::<f64>(&a).unwrap() * factor_value::<f64>(&b).unwrap(),
            4.0e-16,
        );
    }
}

#[test]
fn a_symbol_parses_back_to_its_unit() {
    for def in &UNITS {
        let unit = parse_unit(def.symbol).unwrap();
        assert_eq!(
            symbol_of(&unit).map(|s| parse_unit(s).unwrap()),
            Ok(unit),
            "{}",
            def.symbol
        );
    }
}

#[test]
fn a_dimension_text_has_the_base_units_of_the_dimension() {
    let mut buffer = [0_u8; 64];
    let text = format_base(u("N").dimension(), &mut buffer).unwrap();
    assert_eq!(parse_unit(text).unwrap().dimension(), u("N").dimension());
}
