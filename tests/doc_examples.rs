//! Runnable README and guide examples, with checks for documentation coverage.

mod generated_forms;

const BASE: &str = "https://github.com/ricemath/ricemath-units-glue/blob/main/";

/// The printed result block that follows the first Rust block of a function section of the README.
fn readme_output(name: &str) -> String {
    let readme = include_str!("../README.md");
    let (_, section) = readme.split_once(&format!("\n### `{name}`\n")).unwrap();
    let section = section.split("\n### ").next().unwrap();
    let (_, example) = section.split_once("- **Example:**").unwrap();
    let (_, after) = example.split_once("```text\n").unwrap();
    after.split_once("```").unwrap().0.to_string()
}

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_units_glue::Error> {
    use ricemath_units_glue::{Dimension, Error, convert_text, converter, find_unit};
    let celsius = convert_text(32.0_f64, "degF", "degC")?;
    assert_eq!(celsius.to_bits(), 0.0_f64.to_bits());
    let metres = find_unit("m")?;
    let kilometres = find_unit("km")?;
    let to_km = converter::<f64>(&metres, &kilometres)?;
    let distance = to_km.apply(1000.0)?;
    assert!((distance - 1.0).abs() < f64::EPSILON);
    assert_eq!(metres.dimension(), Dimension::LENGTH);
    Ok::<(), Error>(())
}

#[test]
fn readme_uncertain_block() -> Result<(), ricemath_units_glue::Error> {
    use ricemath_units_glue::Error;
    use ricemath_units_glue::uncertain::{Measured, convert_text_u};
    let m = Measured::new(68.0_f64, 1.8)?;
    let r = convert_text_u(m, "degF", "degC")?;
    assert!((r.value() - 20.0).abs() < 1e-12);
    assert!((r.std_dev() - 1.0).abs() < 1e-12);
    Ok::<(), Error>(())
}

#[test]
fn readme_indexes_every_root_function() {
    // Given root re-exports, when reading the README, then every function has an index row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    // Generated forms follow their plain functions in the documentation.
    let generated = generated_forms::names();
    for line in root.lines().filter(|line| line.starts_with("pub use ")) {
        let Some((_, names)) = line.split_once('{') else {
            continue;
        };
        for name in names.trim_end_matches("};").split(',').map(str::trim) {
            if name.starts_with(char::is_lowercase) && !generated.contains(name) {
                assert!(
                    readme.contains(&format!("- [`{name}`](#{name}): ")),
                    "missing {name}"
                );
            }
        }
    }
}

#[test]
fn readme_rust_blocks_have_tested_bodies() {
    // Given README Rust blocks, when compared with this test file, then their bodies match.
    // The README breaks lines at 72 characters, so compare without white space and trailing commas.
    let squash = |text: &str| {
        text.split_whitespace()
            .collect::<String>()
            .replace(",)", ")")
            .replace(",}", "}")
    };
    let readme = include_str!("../README.md");
    let tests = squash(include_str!("doc_examples.rs"));
    for block in readme.split("```rust\n").skip(1) {
        let (body, _) = block.split_once("```").unwrap();
        assert!(tests.contains(&squash(body)), "untested README example");
    }
}

#[test]
fn metadata_fields_meet_package_and_search_limits() {
    // Given package and repository metadata, when inspected, then search fields meet their limits.
    let package = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    let description = |text: &str| {
        text.lines()
            .find(|line| line.starts_with("description = "))
            .unwrap()
            .split('"')
            .nth(1)
            .unwrap()
            .chars()
            .count()
    };
    assert!(description(package) <= 200);
    assert!(description(metadata) <= 350);
    for (text, key, minimum, maximum) in [
        (package, "keywords", 1, 5),
        (package, "categories", 1, 5),
        (metadata, "topics", 1, 20),
        (metadata, "search_phrases", 10, 20),
    ] {
        let (_, rest) = text.split_once(&format!("{key} = [")).unwrap();
        let (array, _) = rest.split_once(']').unwrap();
        let values = array.split('"').skip(1).step_by(2).collect::<Vec<_>>();
        assert!((minimum..=maximum).contains(&values.len()), "{key}");
        if key != "search_phrases" {
            assert!(values.iter().all(|value| {
                value
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            }));
        }
        if key == "categories" {
            assert!(
                values
                    .iter()
                    .all(|value| matches!(*value, "science" | "parser-implementations" | "no-std"))
            );
        }
    }
}

#[test]
fn guide_pages_have_sections_and_tested_rust_bodies() {
    // Given all README guide tasks, when read, then each has the required sections and tested code.
    let readme = include_str!("../README.md");
    let tests = include_str!("doc_examples.rs")
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n");
    for link in readme.split(&format!("]({BASE}docs/guide/")).skip(1) {
        let (name, _) = link.split_once(')').unwrap();
        if name == "index.md" {
            continue;
        }
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("docs/guide")
            .join(name);
        let page = std::fs::read_to_string(path).unwrap();
        assert!(page.lines().count() <= 70, "{name}: too long");
        for section in [
            "## Inputs",
            "## Errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(page.contains(section), "{name}: missing {section}");
        }
        assert!(page.contains("```rust\n"), "{name}: missing example");
        for block in page.split("```rust\n").skip(1) {
            let (body, _) = block.split_once("```").unwrap();
            let body = body.lines().map(str::trim).collect::<Vec<_>>().join("\n");
            assert!(tests.contains(body.trim()), "{name}: untested example");
        }
    }
}

#[test]
fn build_unit_products_powers_and_roots_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_units_glue::{Error, find_unit, power, product, quotient, root, symbol_of};
    use std::io::{self, Write};
    let inch = find_unit("in")?;
    let area = power(&inch, 2)?;
    assert_eq!(root(&area, 2)?, inch);
    let pressure = quotient(&find_unit("lbf")?, &area)?;
    assert_eq!(pressure, find_unit("psi")?);
    assert_eq!(product(&pressure, &area)?, find_unit("lbf")?);
    assert!(matches!(
        root(&find_unit("gal")?, 3),
        Err(Error::InvalidInput { .. })
    ));
    writeln!(
        io::stdout().lock(),
        "pressure unit: {}",
        symbol_of(&pressure)?
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn convert_si_and_us_customary_units_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_units_glue::{
        Fraction, convert, convert_exact, convert_slice, converter, find_unit,
    };
    use std::io::{self, Write};
    let metres = find_unit("m")?;
    let kilometres = find_unit("km")?;
    let distance = convert(1000.0_f64, &metres, &kilometres)?;
    let reusable = converter::<f64>(&metres, &kilometres)?;
    assert_eq!(distance.to_bits(), reusable.apply(1000.0)?.to_bits());
    let mut readings = [0.0_f64, 1000.0]; // m
    convert_slice(&mut readings, &metres, &kilometres)?;
    assert_eq!(readings, [0.0, 1.0]);
    let exact = convert_exact(Fraction::ONE, &find_unit("atm")?, &find_unit("torr")?)?;
    assert_eq!(exact, Fraction::from_int(760));
    writeln!(
        io::stdout().lock(),
        "{distance} km; {readings:?} km; {exact} torr"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn convert_temperature_scales_and_differences_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_units_glue::{Error, convert_text, parse_unit};
    use std::io::{self, Write};
    let celsius = convert_text(32.0_f64, "degF", "degC")?;
    assert_eq!(celsius.to_bits(), 0.0_f64.to_bits());
    let difference = convert_text(1.0_f64, "delta_degC", "K")?;
    assert_eq!(difference.to_bits(), 1.0_f64.to_bits());
    assert!(matches!(
        parse_unit("degC/m"),
        Err(Error::AffineInCompound { .. })
    ));
    let gradient = parse_unit("delta_degC/m")?;
    assert_eq!(gradient, parse_unit("K/m")?);
    writeln!(
        io::stdout().lock(),
        "{celsius} degC; difference {difference} K"
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn parse_unit_text_and_si_prefixes_block_1() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_units_glue::{convert_text, find_prefix, find_unit, parse_unit};
    use std::io::{self, Write};
    let force = parse_unit("kg*m/s^2")?;
    assert_eq!(force, find_unit("N")?);
    assert_eq!(find_unit("µm")?, find_unit("um")?);
    let kilo = find_prefix("k")?;
    let distance = convert_text(1000.0_f64, "m", "km")?;
    assert_eq!(distance.to_bits(), 1.0_f64.to_bits());
    writeln!(
        io::stdout().lock(),
        "{distance} km; kilo exponent {}",
        kilo.exponent
    )?;
    Ok::<(), Box<dyn core::error::Error>>(())
}

#[test]
fn readme_and_guide_links_resolve_and_index_covers_tasks() {
    // Given README tasks and all guide pages, when following links, then targets stay in the repository and the index covers each task.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("## Which function do I need?"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    for task in readme.split(&format!("]({BASE}docs/guide/")).skip(1) {
        let (name, _) = task.split_once(')').unwrap();
        if name != "index.md" {
            assert!(index.contains(&format!("]({name})")), "unindexed {name}");
        }
    }
    let guides = std::fs::read_dir(root.join("docs/guide")).unwrap();
    let pages =
        core::iter::once(root.join("README.md")).chain(guides.map(|entry| entry.unwrap().path()));
    for path in pages {
        let page = std::fs::read_to_string(&path).unwrap();
        for link in page.split("](").skip(1) {
            let (target, _) = link.split_once(')').unwrap();
            if target.starts_with("https://") && !target.starts_with(BASE) {
                continue;
            }
            let file = target.strip_prefix(BASE).unwrap_or(target);
            let file = file.split('#').next().unwrap();
            if file.is_empty() {
                continue;
            }
            let resolved = path.parent().unwrap().join(file).canonicalize();
            assert!(resolved.is_ok(), "{}: broken {target}", path.display());
            assert!(
                resolved.unwrap().starts_with(root),
                "outside repository: {target}"
            );
        }
    }
}

#[test]
fn all_documentation_rust_blocks_have_tested_bodies() {
    // Given every Rust fence, including edition tags, when inspected, then its body occurs in the runnable tests.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let tests = include_str!("doc_examples.rs")
        .split_whitespace()
        .collect::<String>()
        .replace(",)", ")")
        .replace(",}", "}");
    let guides = std::fs::read_dir(root.join("docs/guide")).unwrap();
    let pages =
        core::iter::once(root.join("README.md")).chain(guides.map(|entry| entry.unwrap().path()));
    for path in pages {
        let page = std::fs::read_to_string(&path).unwrap();
        for block in page.split("```rust").skip(1) {
            let (_, rest) = block.split_once('\n').unwrap();
            let (body, _) = rest.split_once("```").unwrap();
            let body = body
                .split_whitespace()
                .collect::<String>()
                .replace(",)", ")")
                .replace(",}", "}");
            assert!(
                tests.contains(&body),
                "{}: untested Rust block",
                path.display()
            );
        }
    }
}

#[test]
fn format_si_base_units_block_1() -> Result<(), ricemath_units_glue::Error> {
    use ricemath_units_glue::{Dimension, Error, find_unit, format_base, parse_unit, symbol_of};
    let mut buffer = [0_u8; 32];
    let text = format_base(Dimension::PRESSURE, &mut buffer)?;
    assert_eq!(text, "kg*m^-1*s^-2");
    assert_eq!(parse_unit(text)?, find_unit("Pa")?);
    assert_eq!(symbol_of(&find_unit("Btu")?)?, "BTU_IT");
    assert_eq!(format_base(Dimension::DIMENSIONLESS, &mut buffer)?, "1");
    assert!(matches!(
        format_base(Dimension::PRESSURE, &mut []),
        Err(Error::InvalidInput { name: "buf", .. })
    ));
    assert!(symbol_of(&find_unit("km")?).is_err());
    Ok::<(), Error>(())
}

#[test]
fn check_function_argument_units_block_1() -> Result<(), ricemath_units_glue::Error> {
    use ricemath_units_glue::{
        Error, arguments, check_argument, convert, find_argument, find_unit,
    };
    let signature = arguments("ricemath-psychro", "calc_from_rel_hum", "si")?;
    let argument = find_argument("ricemath-psychro", "calc_from_rel_hum", "si", "t_dry_bulb")?;
    assert!(signature.iter().any(|row| row == argument));
    let caller = find_unit("degF")?;
    let map = check_argument(argument, &caller)?;
    assert_eq!(map.pi(), 0);
    let celsius = convert(32.0_f64, &caller, &argument.unit)?;
    assert_eq!(celsius.to_bits(), 0.0_f64.to_bits());
    assert!(matches!(
        check_argument(argument, &find_unit("m")?),
        Err(Error::DimensionMismatch { .. })
    ));
    assert!(find_argument("ricemath-psychro", "calc_from_rel_hum", "si", "missing").is_err());
    Ok::<(), Error>(())
}

#[test]
fn readme_compound_and_argument_block_1() -> Result<(), ricemath_units_glue::Error> {
    use ricemath_units_glue::{Error, parse_unit};
    let source = parse_unit("BTU_IT/(h*ft^2*delta_degF)")?;
    let target = parse_unit("W/(m^2*K)")?;
    assert_eq!(source.dimension(), target.dimension());
    let value =
        ricemath_units_glue::convert_text(1.0_f64, "BTU_IT/(h*ft^2*delta_degF)", "W/(m^2*K)")?;
    assert!((5.67..5.69).contains(&value));
    Ok::<(), Error>(())
}

#[test]
fn readme_compound_and_argument_block_2() -> Result<(), ricemath_units_glue::Error> {
    use ricemath_units_glue::{Error, check_argument, convert, find_argument, find_unit};
    let argument = find_argument("ricemath-psychro", "calc_from_rel_hum", "si", "t_dry_bulb")?;
    let caller_unit = find_unit("degF")?;
    let map = check_argument(argument, &caller_unit)?;
    assert_eq!(map.pi(), 0);
    let value = convert(32.0_f64, &caller_unit, &argument.unit)?;
    assert_eq!(value.to_bits(), 0.0_f64.to_bits());
    Ok::<(), Error>(())
}

#[test]
fn readme_function_example_product() {
    // Given the product example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, find_unit, format_base, product};
        let force = find_unit("N")?;
        let length = find_unit("m")?;
        let energy = product(&force, &length)?;
        let mut buffer = [0_u8; 32];
        println!("{}", format_base(energy.dimension(), &mut buffer)?);
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(out, readme_output("product"), "ACTUAL product:\n{out}");
}

#[test]
fn readme_function_example_quotient() {
    // Given the quotient example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, find_unit, format_base, quotient};
        let length = find_unit("m")?;
        let time = find_unit("s")?;
        let speed = quotient(&length, &time)?;
        let mut buffer = [0_u8; 32];
        println!("{}", format_base(speed.dimension(), &mut buffer)?);
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(out, readme_output("quotient"), "ACTUAL quotient:\n{out}");
}

#[test]
fn readme_function_example_power() {
    // Given the power example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, find_unit, format_base, power};
        let length = find_unit("m")?;
        let volume = power(&length, 3)?;
        let mut buffer = [0_u8; 32];
        println!("{}", format_base(volume.dimension(), &mut buffer)?);
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(out, readme_output("power"), "ACTUAL power:\n{out}");
}

#[test]
fn readme_function_example_root() {
    // Given the root example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, find_unit, format_base, power, root};
        let length = find_unit("m")?;
        let area = power(&length, 2)?;
        let side = root(&area, 2)?;
        let mut buffer = [0_u8; 32];
        println!("{}", format_base(side.dimension(), &mut buffer)?);
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(out, readme_output("root"), "ACTUAL root:\n{out}");
}

#[test]
fn readme_function_example_find_unit() {
    // Given the find_unit example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, find_unit};
        let kilometre = find_unit("km")?;
        println!("{}", kilometre.factor());
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(out, readme_output("find_unit"), "ACTUAL find_unit:\n{out}");
}

#[test]
fn readme_function_example_find_prefix() {
    // Given the find_prefix example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, find_prefix};
        let prefix = find_prefix("k")?;
        println!("{} {} {}", prefix.symbol, prefix.name, prefix.exponent);
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(
        out,
        readme_output("find_prefix"),
        "ACTUAL find_prefix:\n{out}"
    );
}

#[test]
fn readme_function_example_parse_unit() {
    // Given the parse_unit example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, format_base, parse_unit};
        let newton = parse_unit("kg*m/s^2")?;
        let mut buffer = [0_u8; 32];
        println!("{}", format_base(newton.dimension(), &mut buffer)?);
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(
        out,
        readme_output("parse_unit"),
        "ACTUAL parse_unit:\n{out}"
    );
}

#[test]
fn readme_function_example_convert() {
    // Given the convert example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, convert, find_unit};
        let psi = find_unit("psi")?;
        let pascal = find_unit("Pa")?;
        let value = convert(30.0_f64, &psi, &pascal)?;
        println!("{value:.1}");
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(out, readme_output("convert"), "ACTUAL convert:\n{out}");
}

#[test]
fn readme_function_example_convert_exact() {
    // Given the convert_exact example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, Fraction, convert_exact, find_unit};
        let foot = find_unit("ft")?;
        let metre = find_unit("m")?;
        let one = Fraction::from_int(1);
        println!("{}", convert_exact(one, &foot, &metre)?);
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(
        out,
        readme_output("convert_exact"),
        "ACTUAL convert_exact:\n{out}"
    );
}

#[test]
fn readme_function_example_convert_text() {
    // Given the convert_text example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, convert_text};
        let fahrenheit = convert_text(100.0_f64, "degC", "degF")?;
        println!("{fahrenheit}");
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(
        out,
        readme_output("convert_text"),
        "ACTUAL convert_text:\n{out}"
    );
}

#[test]
fn readme_function_example_converter() {
    // Given the converter example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, converter, find_unit};
        let metre = find_unit("m")?;
        let kilometre = find_unit("km")?;
        let to_km = converter::<f64>(&metre, &kilometre)?;
        println!(
            "{} {} {}",
            to_km.ratio(),
            to_km.zero(),
            to_km.apply(2500.0)?
        );
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(out, readme_output("converter"), "ACTUAL converter:\n{out}");
}

#[test]
fn readme_function_example_convert_slice() {
    // Given the convert_slice example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, convert_slice, find_unit};
        let celsius = find_unit("degC")?;
        let fahrenheit = find_unit("degF")?;
        let mut values = [0.0_f64, 100.0];
        convert_slice(&mut values, &celsius, &fahrenheit)?;
        println!("{values:?}");
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(
        out,
        readme_output("convert_slice"),
        "ACTUAL convert_slice:\n{out}"
    );
}

#[test]
fn readme_function_example_factor_value() {
    // Given the factor_value example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, factor_value, find_unit};
        let inch = find_unit("in")?;
        println!("{}", factor_value::<f64>(&inch)?);
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(
        out,
        readme_output("factor_value"),
        "ACTUAL factor_value:\n{out}"
    );
}

#[test]
fn readme_function_example_conversion() {
    // Given the conversion example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, conversion, find_unit};
        let fahrenheit = find_unit("degF")?;
        let celsius = find_unit("degC")?;
        let map = conversion(&fahrenheit, &celsius)?;
        println!("{} {} {}", map.ratio(), map.zero(), map.pi());
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(
        out,
        readme_output("conversion"),
        "ACTUAL conversion:\n{out}"
    );
}

#[test]
fn readme_function_example_format_base() {
    // Given the format_base example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Dimension, Error, format_base};
        let mut buffer = [0_u8; 32];
        println!("{}", format_base(Dimension::PRESSURE, &mut buffer)?);
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(
        out,
        readme_output("format_base"),
        "ACTUAL format_base:\n{out}"
    );
}

#[test]
fn readme_function_example_symbol_of() {
    // Given the symbol_of example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, find_unit, symbol_of};
        let unit = find_unit("Btu")?;
        println!("{}", symbol_of(&unit)?);
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(out, readme_output("symbol_of"), "ACTUAL symbol_of:\n{out}");
}

#[test]
fn readme_function_example_arguments() {
    // Given the arguments example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, arguments};
        let rows = arguments("ricemath-psychro", "calc_from_rel_hum", "si")?;
        println!("{}", rows.len());
        println!(
            "{}",
            rows.iter()
                .map(|row| row.name)
                .collect::<Vec<_>>()
                .join(" ")
        );
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(out, readme_output("arguments"), "ACTUAL arguments:\n{out}");
}

#[test]
fn readme_function_example_find_argument() {
    // Given the find_argument example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, find_argument};
        let argument = find_argument("ricemath-psychro", "calc_from_rel_hum", "si", "t_dry_bulb")?;
        println!("{} {}", argument.name, argument.stated);
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(
        out,
        readme_output("find_argument"),
        "ACTUAL find_argument:\n{out}"
    );
}

#[test]
fn readme_function_example_check_argument() {
    // Given the check_argument example in the README, when it runs, then it prints the block after it.
    let mut out = String::new();
    macro_rules! println {
        ($($arg:tt)*) => {{
            out.push_str(&format!($($arg)*));
            out.push('\n');
        }};
    }
    let result = (|| {
        use ricemath_units_glue::{Error, check_argument, find_argument, find_unit};
        let argument = find_argument("ricemath-psychro", "calc_from_rel_hum", "si", "t_dry_bulb")?;
        let caller = find_unit("degF")?;
        let map = check_argument(argument, &caller)?;
        println!("{} {}", map.ratio(), map.zero());
        Ok::<(), Error>(())
    })();
    result.unwrap();
    assert_eq!(
        out,
        readme_output("check_argument"),
        "ACTUAL check_argument:\n{out}"
    );
}

#[test]
fn readme_quick_start_error_block() {
    // Given the error example in the README, when it runs, then it gives a dimension mismatch.
    let outcome = {
        use ricemath_units_glue::{Error, convert_text};
        let result = convert_text(1.0_f64, "ft", "kg");
        assert!(matches!(result, Err(Error::DimensionMismatch { .. })));
        Ok::<(), Error>(())
    };
    outcome.unwrap();
}

#[test]
fn bulk_guide_one_column() {
    // Given the guide example 'one_column', when it runs, then every assert holds.
    use ricemath_units_glue::{UNITS, bulk::call_batch};
    let at = |s: &str| {
        f64::from(u32::try_from(UNITS.iter().position(|u| u.symbol == s).unwrap()).unwrap())
    };
    let feet = [0.0, 1.0, 10.0];
    let mut metres = [0.0; 3];
    let mut status = [0_i32; 3];
    // Function 0 is convert: inputs value, from, to.
    call_batch(
        0,
        &[&feet, &[at("ft")], &[at("m")]],
        &mut [&mut metres],
        &mut status,
    )
    .unwrap();
    assert_eq!(status, [0, 0, 0]);
    assert_eq!(metres[2], 3.048);
}

#[test]
fn bulk_guide_failed_rows() {
    // Given the guide example 'failed_rows', when it runs, then every assert holds.
    use ricemath_units_glue::{UNITS, bulk::call_batch};
    let at = |s: &str| {
        f64::from(u32::try_from(UNITS.iter().position(|u| u.symbol == s).unwrap()).unwrap())
    };
    let values = [1.0, f64::NAN, 2.0];
    let mut out = [0.0; 3];
    let mut status = [0_i32; 3];
    call_batch(
        0,
        &[&values, &[at("ft")], &[at("m")]],
        &mut [&mut out],
        &mut status,
    )
    .unwrap();
    assert!(out[1].is_nan() && status[1] != 0);
    assert_eq!(status[0], 0);
}

#[test]
fn bulk_guide_chunks() {
    // Given the guide example 'chunks', when it runs, then every assert holds.
    use ricemath_units_glue::{UNITS, bulk::call_batch};
    let at = |s: &str| {
        f64::from(u32::try_from(UNITS.iter().position(|u| u.symbol == s).unwrap()).unwrap())
    };
    let all: [f64; 10] = core::array::from_fn(|i| f64::from(u32::try_from(i).unwrap()));
    let mut out = [0.0; 10];
    let mut status = [0_i32; 10];
    for (v, (o, s)) in all
        .chunks(4)
        .zip(out.chunks_mut(4).zip(status.chunks_mut(4)))
    {
        call_batch(0, &[v, &[at("ft")], &[at("m")]], &mut [o], s).unwrap();
    }
    assert!(status.iter().all(|s| *s == 0));
}

#[test]
fn bulk_guide_threads() {
    // Given the guide example 'threads', when it runs, then every assert holds.
    use ricemath_units_glue::{UNITS, bulk::call_batch};
    let at = |s: &str| {
        f64::from(u32::try_from(UNITS.iter().position(|u| u.symbol == s).unwrap()).unwrap())
    };
    let all: [f64; 8] = core::array::from_fn(|i| f64::from(u32::try_from(i).unwrap()));
    let mut out = [0.0; 8];
    let mut status = [0_i32; 8];
    std::thread::scope(|scope| {
        for (v, (o, s)) in all
            .chunks(2)
            .zip(out.chunks_mut(2).zip(status.chunks_mut(2)))
        {
            scope.spawn(move || {
                call_batch(0, &[v, &[at("ft")], &[at("m")]], &mut [o], s).unwrap();
            });
        }
    });
    assert!(status.iter().all(|s| *s == 0));
}

#[test]
fn numbers_with_an_uncertainty_block_1() -> Result<(), ricemath_units_glue::Error> {
    use ricemath_units_glue::convert_text;
    let metres = convert_text(2.5_f64, "km", "m")?;
    assert_eq!(metres.to_bits(), 2500.0_f64.to_bits());
    Ok::<(), ricemath_units_glue::Error>(())
}

#[test]
fn numbers_with_an_uncertainty_block_2() -> Result<(), ricemath_units_glue::Error> {
    use ricemath_units_glue::convert_text;
    use ricemath_units_glue::uncertain::{Measured, convert_text_u};
    let plain = convert_text(68.0_f64, "degF", "degC")?;
    let exact = convert_text_u(Measured::exact(68.0_f64), "degF", "degC")?;
    assert_eq!(exact.value().to_bits(), plain.to_bits());
    assert_eq!(exact.std_dev().to_bits(), 0.0_f64.to_bits());
    Ok::<(), ricemath_units_glue::Error>(())
}

#[test]
fn numbers_with_an_uncertainty_block_3() -> Result<(), ricemath_units_glue::Error> {
    use ricemath_units_glue::convert_text;
    use ricemath_units_glue::uncertain::{Measured, convert_text_u};
    let plain = convert_text(68.0_f64, "degF", "degC")?;
    let measured = convert_text_u(Measured::new(68.0_f64, 1.8)?, "degF", "degC")?;
    assert!((plain - 20.0).abs() < 1e-12);
    assert!((measured.value() - 20.0).abs() < 1e-12);
    assert!((measured.std_dev() - 1.0).abs() < 1e-12);
    Ok::<(), ricemath_units_glue::Error>(())
}

#[test]
fn numbers_with_an_uncertainty_page_order_and_index_link() {
    // Given the guide page, when read, then its parts come in the stated order and the index links it.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let page =
        std::fs::read_to_string(root.join("docs/guide/numbers-with-an-uncertainty.md")).unwrap();
    let at = |text: &str| page.find(text).unwrap();
    assert!(at("## The plain call") < at("## Without uncertainty nothing changes"));
    assert!(
        at("## Without uncertainty nothing changes")
            < at("## The plain and the measured call side by side")
    );
    assert!(
        at("## The plain and the measured call side by side")
            < at("## Why the offset does not change std_dev")
    );
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    assert!(index.contains("](numbers-with-an-uncertainty.md)"));
}

#[test]
fn bulk_guide_statistics() {
    use ricemath_units_glue::bulk::{BulkStatistics, RunningSummary, call_batch_stats};
    let mut sum = RunningSummary::new();
    let mut stats = [Some(BulkStatistics {
        summary: Some(&mut sum),
        ..Default::default()
    })];
    call_batch_stats(
        0,
        &[&[1.0, f64::NAN, 3.0], &[0.0], &[0.0]],
        None,
        None,
        3,
        0,
        &mut stats,
    )
    .unwrap();
    assert_eq!((sum.count(), sum.failed()), (2, 1));
}
