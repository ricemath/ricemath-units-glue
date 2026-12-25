//! Python module `pyrmathunitsglue._native_pyo3` over `ricemath-units-glue` (pyo3, abi3).
//!
//! The exception classes have the names, the bases and the fields of
//! `python/pyrmathunitsglue/_errors.py`. [`error_to_py`] is the one mapping from a core error to
//! them: it gives the class, the status, the message and the fields that the ctypes layer gives
//! for the same C status.

#![forbid(unsafe_code)]

mod functions;
mod keep;

use pyo3::prelude::*;
use pyo3::types::{IntoPyDict, PyDict, PyTuple};
use ricemath_units_glue::{Dimension, Error};

/// The full name of this module.
const MODULE: &str = "pyrmathunitsglue._native_pyo3";

/// The members of `ErrorKind`, in status order from 0 (as in `_errors.py`).
const KINDS: [&str; 11] = [
    "Ok",
    "InvalidInput",
    "Syntax",
    "UnknownUnit",
    "PrefixNotAllowed",
    "AffineInCompound",
    "DimensionMismatch",
    "NoValue",
    "NullPointer",
    "Panic",
    "UnknownError",
];

/// The kind names of the C function `rm_unitsglue_error_kind_name`, in status order from 0.
const KIND_NAMES: [&str; 10] = [
    "ok",
    "invalid_input",
    "syntax",
    "unknown_unit",
    "prefix_not_allowed",
    "affine_in_compound",
    "dimension_mismatch",
    "no_value",
    "null_pointer",
    "panic",
];

/// The status of `ErrorKind.NoValue`, the one kind with the base `ArithmeticError`.
const NO_VALUE: usize = 7;
/// The status of `ErrorKind.UnknownError`.
const UNKNOWN_ERROR: usize = 10;
/// The bytes of the C `field` text, with its 0 end.
const FIELD_BYTES: usize = 32;
/// The bytes of the C `reason` text, with its 0 end.
const REASON_BYTES: usize = 128;

/// The text cut to at most `n - 1` bytes at a character boundary, as the C detail holds it.
fn cut(s: &str, n: usize) -> &str {
    let mut end = n.saturating_sub(1).min(s.len());
    while !s.is_char_boundary(end) {
        end = end.saturating_sub(1);
    }
    s.get(..end).unwrap_or("")
}

/// The C status of a kind and an optional parameter position: `kind + 256 * (position + 1)`.
fn status_of(kind: usize, position: Option<usize>) -> i64 {
    let kind = i64::try_from(kind).unwrap_or(0);
    position.map_or(kind, |p| {
        let p = i32::try_from(p).unwrap_or(0);
        i64::from(p.saturating_add(1).saturating_mul(256)) + kind
    })
}

/// The kind, the field, the reason and the index of a core error, as the C layer writes them.
fn parts(e: &Error, position: Option<usize>) -> (usize, &'static str, &'static str, Option<usize>) {
    match *e {
        Error::InvalidInput { name, reason } => (1, position.map_or("", |_| name), reason, None),
        Error::Syntax { position, reason } => (2, "", reason, Some(position)),
        Error::UnknownUnit { position } => (3, "", "", Some(position)),
        Error::PrefixNotAllowed { position } => (4, "", "", Some(position)),
        Error::AffineInCompound { position } => (5, "", "", Some(position)),
        Error::DimensionMismatch { .. } => (6, "", "", None),
        Error::NoValue { reason } => (NO_VALUE, "", reason, None),
        _ => (UNKNOWN_ERROR, "", "", None),
    }
}

/// The exception class of a kind; an unknown kind gives `UnknownErrorError`.
fn class_of<'py>(module: &Bound<'py, PyAny>, kind: usize) -> PyResult<Bound<'py, PyAny>> {
    let errors = module.getattr("ERRORS")?;
    match errors.get_item(kind) {
        Ok(cls) => Ok(cls),
        Err(_) => errors.get_item(UNKNOWN_ERROR),
    }
}

/// The exception of a C status with its field, reason and index, as the ctypes layer builds it.
fn build(
    py: Python<'_>,
    status: i64,
    field: &str,
    reason: &str,
    index: Option<usize>,
) -> PyResult<PyErr> {
    let module = py.import(MODULE)?.into_any();
    let kind = usize::try_from(status & 255).unwrap_or(UNKNOWN_ERROR);
    let kind_name = KIND_NAMES.get(kind).copied().unwrap_or("unknown");
    let (name, reason) = (cut(field, FIELD_BYTES), cut(reason, REASON_BYTES));
    let message = format!("{kind_name}: {name}: {reason}");
    let exc = class_of(&module, kind)?.call1((message,))?;
    exc.setattr("status", status)?;
    if kind < KINDS.len() {
        exc.setattr("kind", module.getattr("ErrorKind")?.call1((kind,))?)?;
    } else {
        exc.setattr("kind", kind)?;
    }
    exc.setattr("kind_name", kind_name)?;
    exc.setattr("name", name)?;
    exc.setattr("reason", reason)?;
    let position = status >> 8;
    if position == 0 {
        exc.setattr("position", py.None())?;
    } else {
        exc.setattr("position", position - 1)?;
    }
    if let Some(i) = index.and_then(|i| u64::try_from(i).ok()) {
        exc.setattr("index", i)?;
    }
    Ok(PyErr::from_value(exc))
}

/// The Python exception of a core error: the class, the status, the message and the fields that
/// the ctypes layer raises for the same C status. `position` is the C parameter position of the
/// argument of an `InvalidInput` error, when the function knows it.
#[must_use]
pub fn error_to_py(py: Python<'_>, e: &Error, position: Option<usize>) -> PyErr {
    let (kind, field, reason, index) = parts(e, position);
    let position = if kind == 1 { position } else { None };
    build(py, status_of(kind, position), field, reason, index).unwrap_or_else(|err| err)
}

/// A core error of each kind with test text, for the tests that compare this layer with ctypes.
fn sample(kind: usize, index: usize) -> Option<Error> {
    let reason = "test reason";
    Some(match kind {
        1 => Error::InvalidInput {
            name: "value",
            reason,
        },
        2 => Error::Syntax {
            position: index,
            reason,
        },
        3 => Error::UnknownUnit { position: index },
        4 => Error::PrefixNotAllowed { position: index },
        5 => Error::AffineInCompound { position: index },
        6 => Error::DimensionMismatch {
            from: Dimension::LENGTH,
            to: Dimension::TIME,
        },
        NO_VALUE => Error::NoValue { reason },
        _ => return None,
    })
}

/// Raises the exception of the test core error of `kind` (1 to 7) through [`error_to_py`].
#[pyfunction]
#[pyo3(name = "raise_sample", signature = (kind, position=None, index=0))]
fn raise_sample(
    py: Python<'_>,
    kind: usize,
    position: Option<usize>,
    index: usize,
) -> PyResult<()> {
    match sample(kind, index) {
        Some(e) => Err(error_to_py(py, &e, position)),
        None => Err(pyo3::exceptions::PyValueError::new_err(
            "no sample error for this kind",
        )),
    }
}

/// A new class `type(name, bases, {...})` of this module.
fn new_class<'py>(
    py: Python<'py>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    doc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let ns = PyDict::new(py);
    ns.set_item("__module__", MODULE)?;
    ns.set_item("__doc__", doc)?;
    py.import("builtins")?
        .getattr("type")?
        .call1((name, bases, ns))
}

/// The module: `ErrorKind`, `UnitsGlueError`, one class per kind, `ERRORS` and `EXPORTS`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let builtins = py.import("builtins")?;
    let kinds = py.import("enum")?.getattr("IntEnum")?.call(
        ("ErrorKind", KINDS.join(" ")),
        Some(&[("start", 0)].into_py_dict(py)?),
    )?;
    kinds.setattr("__module__", MODULE)?;
    let base = new_class(
        py,
        "UnitsGlueError",
        &PyTuple::new(py, [builtins.getattr("Exception")?])?,
        "A failure, with the parameter position and only the marked numeric details.",
    )?;
    let errors = PyDict::new(py);
    let exports = PyDict::new(py);
    exports.set_item("UnitsGlueError", &base)?;
    exports.set_item("ErrorKind", &kinds)?;
    for (kind, name) in KINDS.iter().enumerate().skip(1) {
        let parent = if kind == NO_VALUE {
            "ArithmeticError"
        } else {
            "ValueError"
        };
        let bases = PyTuple::new(py, [base.clone(), builtins.getattr(parent)?])?;
        let cls_name = if *name == "Syntax" {
            "UnitSyntaxError".to_owned()
        } else {
            format!("{name}Error")
        };
        let cls = new_class(
            py,
            &cls_name,
            &bases,
            &format!("C error kind {kind}: {name}."),
        )?;
        errors.set_item(kind, &cls)?;
        exports.set_item(cls_name, &cls)?;
    }
    for (name, value) in exports.iter() {
        m.add(name.extract::<String>()?, value)?;
    }
    m.add("ERRORS", errors)?;
    m.add("EXPORTS", exports)?;
    m.add_function(wrap_pyfunction!(raise_sample, m)?)?;
    functions::register(m)?;
    Ok(())
}
