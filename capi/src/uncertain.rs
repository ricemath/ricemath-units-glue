//! The calls of a value with its standard deviation (header `ricemath_unitsglue_uncertain.h`).
use super::{Rd, RmUnitsglueErrorDetail, RmUnitsglueUnitOf, g, put, run, txt};

/// A value with its standard deviation.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmMeasuredOf<V> {
    /// The value.
    pub value: V,
    /// The standard deviation, in the unit of the value.
    pub std_dev: V,
}

/// The `f64` result struct.
pub type RmMeasured = RmMeasuredOf<f64>;
/// The `f32` result struct.
pub type RmMeasuredF32 = RmMeasuredOf<f32>;

export!("Converts `value` with its standard deviation from one unit to another.", rm_unitsglue_convert_u, rm_unitsglue_convert_u_f32,
    (value: [val], std_dev: [val], from: [unit], to: [unit], out: [meas_out]),
    { let m = g::uncertain::convert_u(g::uncertain::Measured::new(value, std_dev).map_err(g::Error::from)?, &from, &to)?; put(out, RmMeasuredOf { value: m.value(), std_dev: m.std_dev() }) });
export!("Converts `value` with its standard deviation between two unit expressions.", rm_unitsglue_convert_text_u, rm_unitsglue_convert_text_u_f32,
    (value: [val], std_dev: [val], from: [*const u8], from_len: [usize], to: [*const u8], to_len: [usize], out: [meas_out]),
    { let m = g::uncertain::convert_text_u(g::uncertain::Measured::new(value, std_dev).map_err(g::Error::from)?, txt(from, from_len)?, txt(to, to_len)?)?; put(out, RmMeasuredOf { value: m.value(), std_dev: m.std_dev() }) });
