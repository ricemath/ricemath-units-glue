//! Worked examples of docs/pages/examples.md: each printed result is checked against the code.

use ricemath_units_glue::uncertain::{Measured, convert_text_u};
use ricemath_units_glue::{Error, convert, convert_text, find_unit, product};

const PAGE: &str = "docs/pages/examples.md";

/// Return the text of the page, or None when the folder of the page is not in the unpacked crate.
fn page() -> Option<String> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(PAGE);
    if !path.parent()?.is_dir() {
        println!("worked examples: docs/pages is not in this crate; skipped");
        return None;
    }
    Some(std::fs::read_to_string(path).expect("the page is in the folder"))
}

/// Return the printed result block that follows the heading of one example.
fn printed(page: &str, heading: &str) -> Option<String> {
    let (_, section) = page.split_once(&format!("\n## {heading}\n"))?;
    let (_, after) = section.split_once("```text\n")?;
    Some(after.split_once("```")?.0.to_string())
}

#[test]
fn psi_to_pascal_result_matches_page() -> Result<(), Error> {
    let Some(page) = page() else { return Ok(()) };
    let pascal = convert_text(150.0_f64, "psi", "Pa")?;
    let line = format!("150 psi = {pascal:.1} Pa\n");
    assert_eq!(
        printed(&page, "Convert a line pressure from psi to pascals"),
        Some(line)
    );
    Ok(())
}

#[test]
fn tank_temperature_result_matches_page() -> Result<(), Error> {
    let Some(page) = page() else { return Ok(()) };
    let tank = Measured::new(68.0_f64, 1.8)?;
    let celsius = convert_text_u(tank, "degF", "degC")?;
    let line = format!(
        "{:.1} degC, standard deviation {:.1} degC\n",
        celsius.value(),
        celsius.std_dev()
    );
    assert_eq!(
        printed(&page, "Convert a tank temperature with its uncertainty"),
        Some(line)
    );
    Ok(())
}

#[test]
fn push_work_result_matches_page() -> Result<(), Error> {
    let Some(page) = page() else { return Ok(()) };
    let newton_metre = product(&find_unit("N")?, &find_unit("m")?)?;
    let kilojoule = find_unit("kJ")?;
    let kilojoules = convert(1000.0_f64, &newton_metre, &kilojoule)?;
    let line = format!("1000 N m = {kilojoules:.3} kJ\n");
    assert_eq!(
        printed(&page, "Find the work of a push in kilojoules"),
        Some(line)
    );
    Ok(())
}

#[test]
fn a_wrong_printed_number_fails() {
    // Given a page with a wrong number, when compared with the code, then the check finds it.
    let Some(page) = page() else { return };
    let wrong = page.replace("150 psi = 1034213.6 Pa", "150 psi = 1034214.6 Pa");
    let pascal = convert_text(150.0_f64, "psi", "Pa").unwrap_or(0.0);
    let line = format!("150 psi = {pascal:.1} Pa\n");
    assert_ne!(
        printed(&wrong, "Convert a line pressure from psi to pascals"),
        Some(line)
    );
}
