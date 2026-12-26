//! One call for a whole column: a table of the functions whose inputs and results are real
//! numbers, and `call_batch` that runs one of them on many rows.
//!
//! A unit is a fixed choice, so a function of the table takes it as the index of the unit in
//! [`crate::UNITS`], written as a real number (an input of length 1 for the whole column).
//! The text of the units is read by the caller one time, not once for each row.
//!
//! # Row status codes
//!
//! A bad row does not stop the call: its results are NaN and its status is one of these codes.
//!
//! | Code | Name | Meaning |
//! |---|---|---|
//! | 0 | [`STATUS_OK`] | the row has a result with the bits of the plain call |
//! | 1 | [`STATUS_INVALID_INPUT`] | a value or a standard deviation is NaN, infinite or negative |
//! | 2 | [`STATUS_DIMENSION_MISMATCH`] | the two units have different dimensions |
//! | 3 | [`STATUS_NO_VALUE`] | the arguments are valid but a result does not fit |
//! | 4 | [`STATUS_UNKNOWN_UNIT`] | a unit index is not a whole number in the unit table |
//! | 5 | [`STATUS_OTHER`] | any other error of the plain function |
//!
//! # References
//!
//! A bulk call has no formula of its own: each row uses the plain function. The sources of
//! each plain function are in `spec/bulk/bulk.yaml` and in the spec file of that function.

use crate::algebra::factor_value;
use crate::batch::Converter;
use crate::batch::converter;
use crate::error::Error;
use crate::float::Float;
use crate::generated::units::UNITS;
use crate::uncertain::Measured;
use crate::unit::Unit;

/// The row is valid.
pub const STATUS_OK: i32 = 0;
/// A value or a standard deviation is not valid.
pub const STATUS_INVALID_INPUT: i32 = 1;
/// The two units have different dimensions.
pub const STATUS_DIMENSION_MISMATCH: i32 = 2;
/// The arguments are valid but a result does not fit.
pub const STATUS_NO_VALUE: i32 = 3;
/// A unit index is not in the unit table.
pub const STATUS_UNKNOWN_UNIT: i32 = 4;
/// Any other error of the plain function.
pub const STATUS_OTHER: i32 = 5;

/// The most inputs of a function of the table.
pub const MAX_INPUTS: usize = 4;
/// The most results of a function of the table.
pub const MAX_OUTPUTS: usize = 2;

/// A function of the bulk table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BulkFunction {
    /// The id given to `call_batch`.
    pub id: u32,
    /// The name of the plain function.
    pub name: &'static str,
    /// The names of the inputs, in order.
    pub inputs: &'static [&'static str],
    /// The names of the results, in order.
    pub outputs: &'static [&'static str],
}

/// The functions that `call_batch` runs. Each id is the position in the table.
pub static BULK_FUNCTIONS: [BulkFunction; 3] = [
    BulkFunction {
        id: 0,
        name: "convert",
        inputs: &["value", "from", "to"],
        outputs: &["result"],
    },
    BulkFunction {
        id: 1,
        name: "convert_u",
        inputs: &["value", "std_dev", "from", "to"],
        outputs: &["value", "std_dev"],
    },
    BulkFunction {
        id: 2,
        name: "factor_value",
        inputs: &["unit"],
        outputs: &["value"],
    },
];

/// An error in the call itself. Nothing is written when it is returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallError {
    /// The function id is not in the table.
    UnknownFunction,
    /// The number of input columns is not the number of inputs of the function.
    InputCount,
    /// The number of output columns is not the number of results of the function.
    OutputCount,
    /// A column has a length that is not the number of rows (an input may have length 1).
    Length,
}

/// The status code of an error of a plain function.
/// # Usage
///
/// Map an [`Error`] to the code in the table at the top of this module.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::bulk::{status_code, STATUS_NO_VALUE};
/// use ricemath_units_glue::Error;
/// assert_eq!(status_code(&Error::NoValue { reason: "x" }), STATUS_NO_VALUE);
/// ```
/// # References
///
/// No formula: see `spec/bulk/bulk.yaml`.
///
/// # See also
/// [`call_batch`].
#[must_use]
pub fn status_code(error: &Error) -> i32 {
    match error {
        Error::InvalidInput { .. } => STATUS_INVALID_INPUT,
        Error::DimensionMismatch { .. } => STATUS_DIMENSION_MISMATCH,
        Error::NoValue { .. } => STATUS_NO_VALUE,
        _ => STATUS_OTHER,
    }
}

fn unit_of<T: Float>(index: T) -> Result<&'static Unit, i32> {
    let wanted = index.to_f64();
    UNITS
        .iter()
        .enumerate()
        .find(|(i, _)| u32::try_from(*i).map(f64::from) == Ok(wanted))
        .map(|(_, def)| &def.unit)
        .ok_or(STATUS_UNKNOWN_UNIT)
}

/// The last converter, kept while the two unit indexes do not change.
struct Cache<T> {
    last: Option<(u64, u64, Result<Converter<T>, i32>)>,
}

impl<T: Float> Cache<T> {
    fn get(&mut self, from: T, to: T) -> Result<Converter<T>, i32> {
        let key = (from.to_f64().to_bits(), to.to_f64().to_bits());
        if let Some((a, b, found)) = self.last {
            if (a, b) == key {
                return found;
            }
        }
        let made = unit_of(from).and_then(|f| {
            unit_of(to).and_then(|t| converter::<T>(f, t).map_err(|e| status_code(&e)))
        });
        self.last = Some((key.0, key.1, made));
        made
    }
}

fn row<T: Float>(
    id: u32,
    inputs: [T; MAX_INPUTS],
    cache: &mut Cache<T>,
) -> Result<[T; MAX_OUTPUTS], i32> {
    let [a, b, c, d] = inputs;
    match id {
        0 => {
            if !a.is_finite() {
                return Err(STATUS_INVALID_INPUT);
            }
            let y = cache.get(b, c)?.apply(a).map_err(|e| status_code(&e))?;
            Ok([y, T::ZERO])
        }
        1 => {
            let m = Measured::new(a, b).map_err(|e| status_code(&Error::from(e)))?;
            if !a.is_finite() {
                return Err(STATUS_INVALID_INPUT);
            }
            let r = cache.get(c, d)?.apply_u(m).map_err(|e| status_code(&e))?;
            Ok([r.value(), r.std_dev()])
        }
        _ => {
            let y = factor_value::<T>(unit_of(a)?).map_err(|e| status_code(&e))?;
            Ok([y, T::ZERO])
        }
    }
}

fn at<T: Float>(column: &[T], index: usize) -> T {
    let found = if column.len() == 1 {
        column.first()
    } else {
        column.get(index)
    };
    found.copied().unwrap_or(T::ZERO)
}

fn run<T: Float>(
    function: u32,
    inputs: &[&[T]],
    outputs: &mut [&mut [T]],
    row_status: &mut [i32],
) -> Result<(), CallError> {
    let entry = BULK_FUNCTIONS
        .iter()
        .find(|f| f.id == function)
        .ok_or(CallError::UnknownFunction)?;
    if inputs.len() != entry.inputs.len() {
        return Err(CallError::InputCount);
    }
    if outputs.len() != entry.outputs.len() {
        return Err(CallError::OutputCount);
    }
    let rows = row_status.len();
    if inputs.iter().any(|c| c.len() != rows && c.len() != 1)
        || outputs.iter().any(|c| c.len() != rows)
    {
        return Err(CallError::Length);
    }
    let mut cache = Cache { last: None };
    let nan = T::from_f64(f64::NAN);
    for (index, status) in row_status.iter_mut().enumerate() {
        let mut values = [T::ZERO; MAX_INPUTS];
        for (slot, column) in values.iter_mut().zip(inputs.iter()) {
            *slot = at(column, index);
        }
        let (results, code) = match row(entry.id, values, &mut cache) {
            Ok(r) => (r, STATUS_OK),
            Err(code) => ([nan; MAX_OUTPUTS], code),
        };
        for (column, value) in outputs.iter_mut().zip(results.iter()) {
            if let Some(cell) = column.get_mut(index) {
                *cell = *value;
            }
        }
        *status = code;
    }
    Ok(())
}

/// Run a function of [`BULK_FUNCTIONS`] on many rows, in `f64`.
/// # Usage
///
/// `inputs` has one column for each input of the function, in table order. A column has the
/// length of `row_status` or the length 1 (its value is used for every row). Each output
/// column and `row_status` have one entry for each row. A bad row has NaN results and a code
/// that is not 0 (see the module doc); the other rows have the bits of the plain call. It
/// does not allocate.
///
/// # Errors
///
/// [`CallError`] for an unknown function id, a wrong number of columns or a column of the
/// wrong length. The error is found before a value is written.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::bulk::call_batch;
/// let mut out = [0.0_f64; 2];
/// let mut status = [0_i32; 2];
/// // factor_value of the unit with index 0 and of the unit with index 1.
/// call_batch(2, &[&[0.0, 1.0]], &mut [&mut out], &mut status)?;
/// assert_eq!(status, [0, 0]);
/// # Ok::<(), ricemath_units_glue::bulk::CallError>(())
/// ```
/// # References
///
/// Each row uses the plain function of the table ([`crate::convert()`],
/// [`crate::uncertain::convert_u`], [`crate::factor_value`]); the sources of each are in
/// `spec/bulk/bulk.yaml` and in the spec of that function (`spec/convert.yaml`,
/// `spec/uncertain.yaml`, `spec/algebra.yaml`). A bulk call has no formula of its own.
///
/// # See also
/// [`call_batch_f32`], [`BULK_FUNCTIONS`].
pub fn call_batch(
    function: u32,
    inputs: &[&[f64]],
    outputs: &mut [&mut [f64]],
    row_status: &mut [i32],
) -> Result<(), CallError> {
    run::<f64>(function, inputs, outputs, row_status)
}

/// Run a function of [`BULK_FUNCTIONS`] on many rows, in `f32`.
/// # Usage
///
/// The same as [`call_batch`] with `f32` columns; each row has the bits of the plain call in
/// `f32`.
///
/// # Errors
///
/// [`CallError`], as [`call_batch`].
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::bulk::call_batch_f32;
/// let mut out = [0.0_f32; 1];
/// let mut status = [0_i32; 1];
/// call_batch_f32(2, &[&[0.0]], &mut [&mut out], &mut status)?;
/// assert_eq!(status, [0]);
/// # Ok::<(), ricemath_units_glue::bulk::CallError>(())
/// ```
/// # References
///
/// Each row uses the plain function of the table; its sources are in `spec/bulk/bulk.yaml`
/// and in the spec of that function. A bulk call has no formula of its own. See
/// [`crate::convert()`], [`crate::uncertain::convert_u`] and [`crate::factor_value`].
///
/// # See also
/// [`call_batch`].
pub fn call_batch_f32(
    function: u32,
    inputs: &[&[f32]],
    outputs: &mut [&mut [f32]],
    row_status: &mut [i32],
) -> Result<(), CallError> {
    run::<f32>(function, inputs, outputs, row_status)
}

pub use num_core::bulk::{
    BulkError, BulkStatistics, Groups, Histogram, LimitCount, RunningSummary,
};

/// An error of [`call_batch_stats`]. Nothing is written and nothing is recorded when it is returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatsCallError {
    /// The call itself is wrong (function id, number of columns, length of a column).
    Call(CallError),
    /// A statistics part is wrong (a group number, or too few group numbers for the rows).
    Statistics(BulkError),
}

impl From<CallError> for StatsCallError {
    fn from(error: CallError) -> Self {
        Self::Call(error)
    }
}

impl From<BulkError> for StatsCallError {
    fn from(error: BulkError) -> Self {
        Self::Statistics(error)
    }
}

fn run_stats<T: Float>(
    function: u32,
    inputs: &[&[T]],
    mut outputs: Option<&mut [&mut [T]]>,
    mut row_status: Option<&mut [i32]>,
    rows: usize,
    first_row: u64,
    stats: &mut [Option<BulkStatistics<'_, '_>>],
) -> Result<(), StatsCallError> {
    let entry = BULK_FUNCTIONS
        .iter()
        .find(|f| f.id == function)
        .ok_or(CallError::UnknownFunction)?;
    if inputs.len() != entry.inputs.len() {
        return Err(CallError::InputCount.into());
    }
    let out_count = outputs.as_ref().map_or(entry.outputs.len(), |o| o.len());
    if out_count != entry.outputs.len() || stats.len() != entry.outputs.len() {
        return Err(CallError::OutputCount.into());
    }
    let bad_output = outputs
        .as_ref()
        .is_some_and(|o| o.iter().any(|c| c.len() != rows));
    let bad_status = row_status.as_ref().is_some_and(|s| s.len() != rows);
    if inputs.iter().any(|c| c.len() != rows && c.len() != 1) || bad_output || bad_status {
        return Err(CallError::Length.into());
    }
    let rows64 = u64::try_from(rows).map_err(|_| CallError::Length)?;
    let end = first_row.checked_add(rows64).ok_or(CallError::Length)?;
    for part in stats.iter().flatten() {
        part.check()?;
        if let Some(g) = &part.groups {
            if u64::try_from(g.ids.len()).map_or(true, |n| n < end) {
                return Err(BulkError::RowOutOfRange { row: end - 1 }.into());
            }
        }
    }
    let mut cache = Cache { last: None };
    let nan = T::from_f64(f64::NAN);
    for index in 0..rows {
        let mut values = [T::ZERO; MAX_INPUTS];
        for (slot, column) in values.iter_mut().zip(inputs.iter()) {
            *slot = at(column, index);
        }
        let (results, code) = match row(entry.id, values, &mut cache) {
            Ok(r) => (r, STATUS_OK),
            Err(code) => ([nan; MAX_OUTPUTS], code),
        };
        if let Some(columns) = outputs.as_deref_mut() {
            for (column, value) in columns.iter_mut().zip(results.iter()) {
                if let Some(cell) = column.get_mut(index) {
                    *cell = *value;
                }
            }
        }
        if let Some(cell) = row_status.as_deref_mut().and_then(|s| s.get_mut(index)) {
            *cell = code;
        }
        let number = first_row + u64::try_from(index).unwrap_or(0);
        for (part, value) in stats.iter_mut().zip(results.iter()) {
            if let Some(part) = part {
                let good = (code == STATUS_OK).then(|| value.to_f64());
                part.record(number, good)?;
            }
        }
    }
    Ok(())
}

/// Run a function of [`BULK_FUNCTIONS`] on many rows, in `f64`, and fill statistics of the results.
/// # Usage
///
/// The same as [`call_batch`], with these changes. `rows` is the number of rows. `outputs` and
/// `row_status` may be `None`: a column that is absent is not stored, so a user who wants only
/// the statistics of a very large table needs no result column and no allocation. `stats` has one
/// entry for each result of the function; an entry that is `Some` is filled by this call with the
/// results of that column, in row order. `first_row` is the number of the first row of this
/// call in the whole file: a file in chunks gives correct row numbers for the smallest and the
/// largest value, and the same statistics objects continue over the chunks. A group number
/// list (`Groups::ids`) is indexed by the row number in the whole file.
///
/// The statistics describe the results of the formula for the given inputs. They do not describe
/// the uncertainty of the inputs. A failed row (a status that is not 0, or a result that is
/// not finite) is counted as failed and left out of the mean, the limits and the histogram. A
/// percentile from a histogram ([`Histogram::quantile_bounds`]) is a range between two bin edges,
/// not one number. A call with no statistics part gives the same result bits as [`call_batch`].
///
/// # Errors
///
/// [`StatsCallError`]: the errors of [`call_batch`], and a group number that is not below the
/// number of group summaries or a list of group numbers that is too short. They are found
/// before a value is written or recorded.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::bulk::{call_batch_stats, BulkStatistics, RunningSummary};
/// let mut sum = RunningSummary::new();
/// let mut stats = [Some(BulkStatistics { summary: Some(&mut sum), ..Default::default() })];
/// // factor_value of the units with index 0 and 1; no result column is stored.
/// call_batch_stats(2, &[&[0.0, 1.0]], None, None, 2, 0, &mut stats)?;
/// drop(stats);
/// assert_eq!(sum.count() + sum.failed(), 2);
/// # Ok::<(), ricemath_units_glue::bulk::StatsCallError>(())
/// ```
/// # References
///
/// - Welford, B. P. (1962). Note on a Method for Calculating Corrected Sums of Squares and
///   Products. Technometrics 4(3), 419-420. doi:10.1080/00401706.1962.10490022. Locator:
///   missing. Read: none. Cited for the one-value update of the mean and the sum of squares.
/// - Chan, T. F., Golub, G. H. and `LeVeque`, R. J. (1983). Algorithms for Computing the Sample
///   Variance: Analysis and Recommendations. The American Statistician 37(3), 242-247.
///   doi:10.1080/00031305.1983.10483115. Locator: missing. Read: none. Cited for the merge of two
///   parts.
///
/// The formulas are derived in the source of `ricemath_core::bulk::RunningSummary`; the limit
/// counts, the histogram and the groups are plain counting.
///
/// # See also
/// [`call_batch`], [`call_batch_stats_f32`], [`merge_statistics`].
pub fn call_batch_stats(
    function: u32,
    inputs: &[&[f64]],
    outputs: Option<&mut [&mut [f64]]>,
    row_status: Option<&mut [i32]>,
    rows: usize,
    first_row: u64,
    stats: &mut [Option<BulkStatistics<'_, '_>>],
) -> Result<(), StatsCallError> {
    run_stats::<f64>(
        function, inputs, outputs, row_status, rows, first_row, stats,
    )
}

/// Run a function of [`BULK_FUNCTIONS`] on many rows, in `f32`, and fill statistics of the results.
/// # Usage
///
/// The same as [`call_batch_stats`] with `f32` columns. Each result is widened to `f64`
/// (exact) before it is recorded. The statistics describe the results of the formula, not the
/// uncertainty of the inputs; a failed row is counted and left out.
///
/// # Errors
///
/// [`StatsCallError`], as [`call_batch_stats`].
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::bulk::{call_batch_stats_f32, BulkStatistics, RunningSummary};
/// let mut sum = RunningSummary::new();
/// let mut stats = [Some(BulkStatistics { summary: Some(&mut sum), ..Default::default() })];
/// call_batch_stats_f32(2, &[&[0.0]], None, None, 1, 0, &mut stats)?;
/// drop(stats);
/// assert_eq!(sum.count() + sum.failed(), 1);
/// # Ok::<(), ricemath_units_glue::bulk::StatsCallError>(())
/// ```
/// # References
///
/// The same sources as [`call_batch_stats`]: Welford (1962), doi:10.1080/00401706.1962.10490022,
/// and Chan, Golub and `LeVeque` (1983), doi:10.1080/00031305.1983.10483115. Locator: missing.
/// Read: none.
///
/// # See also
/// [`call_batch_stats`].
pub fn call_batch_stats_f32(
    function: u32,
    inputs: &[&[f32]],
    outputs: Option<&mut [&mut [f32]]>,
    row_status: Option<&mut [i32]>,
    rows: usize,
    first_row: u64,
    stats: &mut [Option<BulkStatistics<'_, '_>>],
) -> Result<(), StatsCallError> {
    run_stats::<f32>(
        function, inputs, outputs, row_status, rows, first_row, stats,
    )
}

/// Merge the statistics of `other` into `into`, for example the parts of four threads.
/// # Usage
///
/// Each thread fills its own [`BulkStatistics`] over its own rows (with the right `first_row`),
/// then the parts are merged one by one. Both must have the same parts: the same limits, the same
/// histogram edges and the same number of groups. The statistics describe the results, not the
/// uncertainty of the inputs. After a merge the last bits of the mean and the variance can differ
/// from one pass in order; the counts, the smallest and the largest value with their rows stay equal.
///
/// # Errors
///
/// [`BulkError`] when the parts do not fit (a limit, the histogram edges or the number of
/// groups differ, or a part is present in only one of them). Some parts may be merged already when
/// the error is returned.
///
/// # Examples
///
/// ```
/// use ricemath_units_glue::bulk::{merge_statistics, BulkStatistics, RunningSummary};
/// let (mut a, mut b) = (RunningSummary::new(), RunningSummary::new());
/// a.push(0, 1.0);
/// b.push(1, 3.0);
/// let mut x = BulkStatistics { summary: Some(&mut a), ..Default::default() };
/// let y = BulkStatistics { summary: Some(&mut b), ..Default::default() };
/// merge_statistics(&mut x, &y)?;
/// drop(x);
/// assert_eq!(a.count(), 2);
/// # Ok::<(), ricemath_units_glue::bulk::BulkError>(())
/// ```
/// # References
///
/// - Chan, T. F., Golub, G. H. and `LeVeque`, R. J. (1983). Algorithms for Computing the Sample
///   Variance: Analysis and Recommendations. The American Statistician 37(3), 242-247.
///   doi:10.1080/00031305.1983.10483115. Locator: missing. Read: none. Cited for the pairwise
///   merge of two parts; the formula is derived in the source of
///   `ricemath_core::bulk::RunningSummary`.
///
/// # See also
/// [`call_batch_stats`].
pub fn merge_statistics(
    into: &mut BulkStatistics<'_, '_>,
    other: &BulkStatistics<'_, '_>,
) -> Result<(), BulkError> {
    if into.summary.is_some() != other.summary.is_some()
        || into.histogram.is_some() != other.histogram.is_some()
        || into.groups.is_some() != other.groups.is_some()
    {
        return Err(BulkError::EdgesMismatch);
    }
    if into.limits.len() != other.limits.len() {
        return Err(BulkError::LimitMismatch);
    }
    if let (Some(a), Some(b)) = (into.summary.as_deref_mut(), other.summary.as_deref()) {
        a.merge(b);
    }
    for (a, b) in into.limits.iter_mut().zip(other.limits.iter()) {
        a.merge(b)?;
    }
    if let (Some(a), Some(b)) = (into.histogram.as_deref_mut(), other.histogram.as_deref()) {
        a.merge(b)?;
    }
    if let (Some(a), Some(b)) = (into.groups.as_mut(), other.groups.as_ref()) {
        if a.summaries.len() != b.summaries.len() {
            return Err(BulkError::GroupOutOfRange { row: 0 });
        }
        for (x, y) in a.summaries.iter_mut().zip(b.summaries.iter()) {
            x.merge(y);
        }
    }
    Ok(())
}
