//! Whole-task functions: one call gives the complete answer in one record.
//!
//! [`convert_table`] converts a table of values, each with its own unit text, to one target
//! unit. [`convert_table_u`] does the same for measured values. A bad row does not stop the
//! table: its error is stored in `errors`, it is counted in the [`TableSummary`], and the
//! other rows have their results. Every call uses the public functions of this crate; no
//! formula is written a second time.

use crate::dimension::Dimension;
use crate::error::{Error, invalid};
use crate::float::Float;
use crate::parse::parse_unit;
use crate::uncertain::Measured;
use crate::unit::Unit;

/// The counts of one table conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableSummary {
    /// The number of rows that were converted.
    pub converted: usize,
    /// The number of rows with an error.
    pub failed: usize,
    /// The index of the first row with an error, or `None`.
    pub first_failed: Option<usize>,
    /// The dimension of the target unit.
    pub dimension: Dimension,
}

/// Check the lengths and parse the target unit, in the order of the signature.
fn prepare(
    rows: usize,
    from_len: usize,
    to_unit: &str,
    out_len: usize,
    errors_len: usize,
) -> Result<Unit, Error> {
    let reason = "must have the length of values";
    if from_len != rows {
        return Err(invalid("from_units", reason));
    }
    let target = parse_unit(to_unit)?;
    if out_len != rows {
        return Err(invalid("out", reason));
    }
    if errors_len != rows {
        return Err(invalid("errors", reason));
    }
    Ok(target)
}

/// Run the table with one row function; `bad` is the output of a failed row.
fn run<V: Copy>(
    values: &[V],
    from_units: &[&str],
    target: &Unit,
    out: &mut [V],
    errors: &mut [Option<Error>],
    bad: V,
    row: impl Fn(V, &Unit, &Unit) -> Result<V, Error>,
    keep_on_error: bool,
) -> TableSummary {
    let mut summary = TableSummary {
        converted: 0,
        failed: 0,
        first_failed: None,
        dimension: target.dimension(),
    };
    let mut last: Option<(&str, Result<Unit, Error>)> = None;
    let rows = values.iter().zip(from_units).zip(out).zip(errors);
    for (index, (((value, text), slot), err)) in rows.enumerate() {
        let parsed = match &last {
            Some((previous, result)) if previous == text => *result,
            _ => {
                let result = parse_unit(text);
                last = Some((text, result));
                result
            }
        };
        match parsed.and_then(|unit| row(*value, &unit, target)) {
            Ok(result) => {
                *slot = result;
                *err = None;
                summary.converted += 1;
            }
            Err(e) => {
                if !keep_on_error {
                    *slot = bad;
                }
                *err = Some(e);
                summary.failed += 1;
                summary.first_failed.get_or_insert(index);
            }
        }
    }
    summary
}

/// Convert a table of values, each with its own unit text, to one target unit.
/// # Usage
///
/// Units: `values[i]` is in the unit `from_units[i]`; `out[i]` is in `to_unit`. Parse
/// `to_unit` one time; parse each row text, and use the parsed unit again when a row text
/// equals the text of the row before. A temperature unit with an offset (`degF`, `degC`)
/// works as in [`crate::convert_text`]. A bad row has the output NaN and its error in
/// `errors`; a good row has `None` in `errors`. Range: 0 rows is correct (all counts 0).
///
/// # Errors
///
/// Of the whole call: [`Error::InvalidInput`] (`from_units`, `out` or `errors`) with the
/// reason "must have the length of values"; the parse error of `to_unit`. Of one row: a
/// value that is not finite is [`Error::InvalidInput`] (`value`); the parse errors of the
/// row text; [`Error::DimensionMismatch`]; the errors of [`crate::convert()`].
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::whole_task::convert_table;
/// let mut out = [0.0_f64; 3];
/// let mut errors = [None; 3];
/// let s = convert_table(&[12.0, 3.0, 250.0], &["in", "ft", "cm"], "m", &mut out, &mut errors)?;
/// assert_eq!((s.converted, s.failed, s.first_failed), (3, 0, None));
/// assert!((out[0] - 0.3048).abs() < 1e-12); // 12 in = 0.3048 m
/// # Ok::<(), ricemath_units_glue::Error>(())
/// ```
/// # How it fits
/// It calls [`crate::parse_unit`] and [`crate::convert()`] for each row. For one value use
/// [`crate::convert_text`]. For measured values use [`convert_table_u`].
///
/// # See also
/// [`convert_table_u`].
/// # References
///
/// - Method: `docs/methods/whole_task.md#convert_table`.
/// - Gap: same method as convert; NIST SP 811 was not read.
pub fn convert_table<T: Float>(
    values: &[T],
    from_units: &[&str],
    to_unit: &str,
    out: &mut [T],
    errors: &mut [Option<Error>],
) -> Result<TableSummary, Error> {
    let target = prepare(values.len(), from_units.len(), to_unit, out.len(), errors.len())?;
    let nan = T::from_f64(f64::NAN);
    Ok(run(
        values,
        from_units,
        &target,
        out,
        errors,
        nan,
        |value, from, to| {
            if !value.is_finite() {
                return Err(invalid("value", "must be finite"));
            }
            crate::convert::convert(value, from, to)
        },
        false,
    ))
}

/// Convert a table of measured values, each with its own unit text, to one target unit.
/// # Usage
///
/// Same as [`convert_table`], with [`crate::uncertain::convert_u`] for each row. The standard
/// deviation has the scale factor only, never the offset. Rule for a bad row: `out[i]` is a
/// `Measured` with value NaN and standard deviation 0 (the type permits it), and its error
/// is in `errors`.
///
/// # Errors
///
/// The same as [`convert_table`]; a row also fails with [`Error::InvalidInput`] (`std_dev`)
/// when the new standard deviation is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::uncertain::Measured;
/// use ricemath_units_glue::whole_task::convert_table_u;
/// let m = Measured::new(1.0_f64, 0.5)?;
/// let mut out = [m];
/// let mut errors = [None];
/// let s = convert_table_u(&[m], &["km"], "m", &mut out, &mut errors)?;
/// assert_eq!(s.converted, 1);
/// assert_eq!(out[0].std_dev(), 500.0);
/// # Ok::<(), ricemath_units_glue::Error>(())
/// ```
/// # How it fits
/// It is [`convert_table`] for values with a standard deviation.
///
/// # See also
/// [`convert_table`].
/// # References
///
/// - Method: `docs/methods/whole_task.md#convert_table_u`.
/// - Gap: propagation of uncertainty (JCGM 100:2008) was not read.
pub fn convert_table_u<T: Float>(
    values: &[Measured<T>],
    from_units: &[&str],
    to_unit: &str,
    out: &mut [Measured<T>],
    errors: &mut [Option<Error>],
) -> Result<TableSummary, Error> {
    let target = prepare(values.len(), from_units.len(), to_unit, out.len(), errors.len())?;
    let bad = Measured::new(T::from_f64(f64::NAN), T::ZERO).map_err(Error::from)?;
    Ok(run(
        values,
        from_units,
        &target,
        out,
        errors,
        bad,
        |value, from, to| crate::uncertain::convert_u(value, from, to),
        false,
    ))
}
