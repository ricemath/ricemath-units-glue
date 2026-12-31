//! Tests of the conversion of a value with its standard deviation.
use ricemath_units_glue::uncertain::{Measured, convert_text_u, convert_u};
use ricemath_units_glue::{Error, Unit, convert, converter, parse_unit};

fn unit(s: &str) -> Unit {
    parse_unit(s).unwrap()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 4.0 * f64::EPSILON * b.abs().max(1e-300)
}

#[test]
fn degf_to_degc_never_adds_offset() {
    // Given 68 degF with std_dev 1.8, when converted to degC, then 20 with std_dev 1.
    let r = convert_u(
        Measured::new(68.0_f64, 1.8).unwrap(),
        &unit("degF"),
        &unit("degC"),
    )
    .unwrap();
    assert!(close(r.value(), 20.0));
    assert!(close(r.std_dev(), 1.0));
}

#[test]
fn degc_to_k_keeps_std_dev() {
    // Exact: 25 degC is 298.15 K, and the std_dev 0.3 stays 0.3.
    let r = convert_u(
        Measured::new(25.0_f64, 0.3).unwrap(),
        &unit("degC"),
        &unit("K"),
    )
    .unwrap();
    assert!(close(r.value(), 298.15));
    assert!(close(r.std_dev(), 0.3));
}

#[test]
fn kmh_to_ms_is_exact_fraction() {
    // Exact: 36 km/h is 10 m/s; the factor is 5/18, so std_dev 1.8 gives 0.5.
    let r = convert_text_u(Measured::new(36.0_f64, 1.8).unwrap(), "km/h", "m/s").unwrap();
    assert!(close(r.value(), 10.0));
    assert!(close(r.std_dev(), 0.5));
}

#[test]
fn pi_unit_uses_the_rounded_ratio_with_pi() {
    // Exact: 180 deg is pi rad, so std_dev 18 deg is pi / 10 rad.
    let r = convert_text_u(Measured::new(180.0_f64, 18.0).unwrap(), "deg", "rad").unwrap();
    let c = convert(
        180.0_f64,
        &parse_unit("deg").unwrap(),
        &parse_unit("rad").unwrap(),
    )
    .unwrap();
    assert_eq!(r.value().to_bits(), c.to_bits());
    assert!((r.std_dev() - core::f64::consts::PI / 10.0).abs() < 1e-14);
}

#[test]
fn zero_std_dev_keeps_plain_bits() {
    // Given std_dev 0, when converted, then the value has the plain bits and std_dev is 0.
    for (v, a, b) in [
        (68.0_f64, "degF", "degC"),
        (0.1, "km", "m"),
        (-3.3, "degC", "K"),
    ] {
        let (f, t) = (unit(a), unit(b));
        let r = convert_u(Measured::exact(v), &f, &t).unwrap();
        assert_eq!(r.value().to_bits(), convert(v, &f, &t).unwrap().to_bits());
        assert_eq!(r.std_dev().to_bits(), 0.0_f64.to_bits());
    }
    let r = convert_u(Measured::exact(1.5_f32), &unit("km"), &unit("m")).unwrap();
    assert_eq!(
        r.value().to_bits(),
        convert(1.5_f32, &unit("km"), &unit("m")).unwrap().to_bits()
    );
}

#[test]
fn round_trip_restores_std_dev() {
    let m = Measured::new(12.5_f64, 0.7).unwrap();
    let there = convert_u(m, &unit("degF"), &unit("degC")).unwrap();
    let back = convert_u(there, &unit("degC"), &unit("degF")).unwrap();
    assert!(close(back.std_dev(), 0.7) && (back.value() - 12.5).abs() < 1e-12);
}

#[test]
fn apply_u_matches_convert_u() {
    let (f, t) = (unit("degF"), unit("degC"));
    let m = Measured::new(50.0_f64, 2.0).unwrap();
    assert_eq!(
        converter::<f64>(&f, &t).unwrap().apply_u(m).unwrap(),
        convert_u(m, &f, &t).unwrap()
    );
}

#[test]
fn bad_std_dev_names_std_dev() {
    for bad in [-1.0_f64, f64::INFINITY, f64::NAN, f64::NEG_INFINITY] {
        assert!(matches!(
            Measured::new(1.0, bad).map_err(Error::from),
            Err(Error::InvalidInput {
                name: "std_dev",
                ..
            })
        ));
    }
    assert_eq!(
        convert_text_u(Measured::new(1.0_f64, -0.0).unwrap(), "m", "m")
            .unwrap()
            .std_dev()
            .to_bits(),
        0.0_f64.to_bits()
    );
}

#[test]
fn different_dimensions_are_an_error() {
    let r = convert_u(Measured::exact(1.0_f64), &unit("m"), &unit("s"));
    assert!(matches!(r, Err(Error::DimensionMismatch { .. })));
}

#[test]
fn std_dev_overflow_is_an_error_not_infinity() {
    // The value 1 stays finite; std_dev * 1000 overflows.
    let m = Measured::new(1.0_f64, f64::MAX / 10.0).unwrap();
    let r = convert_u(m, &unit("km"), &unit("m"));
    assert!(matches!(
        r,
        Err(Error::InvalidInput {
            name: "std_dev",
            ..
        })
    ));
}

#[test]
fn bad_value_is_an_error() {
    let r = convert_u(Measured::exact(f64::NAN), &unit("m"), &unit("m"));
    assert!(matches!(r, Err(Error::InvalidInput { name: "value", .. })));
}

/// A small generator with a fixed seed (xorshift64*), so the Monte Carlo runs are the same each time.
struct Rng(u64);

impl Rng {
    fn next_unit(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let bits = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32;
        (f64::from(u32::try_from(bits).unwrap()) + 0.5) / 4_294_967_296.0
    }

    fn normal(&mut self) -> f64 {
        let (a, b) = (self.next_unit(), self.next_unit());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

/// Monte Carlo: the mean and the spread of simulated conversions match `convert_u`.
fn monte_carlo(value: f64, sd: f64, from: &str, to: &str) {
    let (f, t) = (unit(from), unit(to));
    let n = 20_000_u32;
    let nf = f64::from(n);
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let (mut sum, mut sum_sq) = (0.0_f64, 0.0_f64);
    for _ in 0..n {
        let y = convert(value + sd * rng.normal(), &f, &t).unwrap();
        sum += y;
        sum_sq += y * y;
    }
    let mean = sum / nf;
    let sim_sd = (sum_sq / nf - mean * mean).sqrt();
    let r = convert_u(Measured::new(value, sd).unwrap(), &f, &t).unwrap();
    // The standard error of a sample standard deviation is about sd / sqrt(2 n); allow 5 times it.
    let tol = 5.0 * r.std_dev() / (2.0 * nf).sqrt();
    assert!(
        (sim_sd - r.std_dev()).abs() <= tol,
        "{from}->{to}: sd {sim_sd} vs {}",
        r.std_dev()
    );
    let mean_tol = 5.0 * r.std_dev() / (nf).sqrt();
    assert!(
        (mean - r.value()).abs() <= mean_tol,
        "{from}->{to}: mean {mean} vs {}",
        r.value()
    );
}

#[test]
fn monte_carlo_degf_to_degc() {
    // Given a fixed seed, when 20000 samples of 68 degF (std_dev 1.8) are converted, then the spread is 1.
    monte_carlo(68.0, 1.8, "degF", "degC");
}

#[test]
fn monte_carlo_kmh_to_ms() {
    monte_carlo(36.0, 1.8, "km/h", "m/s");
}

#[test]
fn monte_carlo_psi_to_pa() {
    monte_carlo(14.7, 0.2, "psi", "Pa");
}
