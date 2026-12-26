//! The public functions of the ctypes package `pyrmathunitsglue`, grouped by the crate source module.
//!
//! Each function has the name, the parameter names and the f64 and `_f32` forms of the ctypes
//! layer. A core error goes through [`crate::error_to_py`] with the C parameter list of the C
//! function, so the status, the position and the fields equal the ctypes layer. Python inputs are
//! read first (as the ctypes layer encodes all arguments before the call); the pure math runs with
//! the GIL released.

use num_core::Fraction;
use pyo3::buffer::PyBuffer;
use pyo3::exceptions::{PyIndexError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use ricemath_units_glue as g;
use ricemath_units_glue::{
    Argument, Conversion, Dimension, Error, Prefix, Role, Unit, algebra, rational,
};

/// The reason of the C layer for an affine unit as input.
const AFFINE: &str = "an affine unit (degC, degF) cannot enter a product, quotient, power or root";

/// The record classes and their fields, as the ctypes layer builds them.
const RECORDS: [(&str, &[&str]); 5] = [
    ("Rational", &["num", "den"]),
    ("Conversion", &["ratio", "pi", "zero"]),
    (
        "Unit",
        &[
            "exponents",
            "pi",
            "factor_num",
            "factor_den",
            "offset_num",
            "offset_den",
            "value",
        ],
    ),
    ("Prefix", &["symbol", "name", "exponent"]),
    (
        "Argument",
        &[
            "krate",
            "function",
            "variant",
            "name",
            "stated",
            "expression",
            "role",
            "unit",
        ],
    ),
];

/// A failure: a Python error of an input, or a core error.
enum Fail {
    /// A Python error (type, attribute, index or overflow).
    Py(PyErr),
    /// A core error, mapped with the C parameter list.
    Core(Error),
}

impl From<PyErr> for Fail {
    fn from(e: PyErr) -> Self {
        Self::Py(e)
    }
}

impl From<core::convert::Infallible> for Fail {
    fn from(e: core::convert::Infallible) -> Self {
        match e {}
    }
}

impl From<Error> for Fail {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}

/// The result of an inner function.
type Out<T> = Result<T, Fail>;

/// The Python result: a core error gets the position of its name in the C parameter list.
fn done<T>(py: Python<'_>, r: Out<T>, params: &[&str]) -> PyResult<T> {
    r.map_err(|f| match f {
        Fail::Py(e) => e,
        Fail::Core(e) => {
            let position = match e {
                Error::InvalidInput { name, .. } => params.iter().position(|p| *p == name),
                _ => None,
            };
            crate::error_to_py(py, &e, position)
        }
    })
}

/// The float type of a form: `f64` or `f32`.
trait Val: Copy + Send + Sync + Into<f64> + for<'a, 'py> FromPyObject<'a, 'py, Error = PyErr> {
    /// The value of the factor of a unit in this float type (as the C `value` field).
    fn of(u: &Unit) -> Result<Self, Error>;
    /// The value of the factor ([`g::factor_value`]).
    fn factor(u: &Unit) -> Result<Self, Error>;
    /// [`g::convert`] in this float type.
    fn convert(v: Self, from: &Unit, to: &Unit) -> Result<Self, Error>;
    /// [`g::convert_text`] in this float type.
    fn convert_text(v: Self, from: &str, to: &str) -> Result<Self, Error>;
}

impl Val for f64 {
    fn of(u: &Unit) -> Result<Self, Error> {
        Ok(u.value())
    }
    fn factor(u: &Unit) -> Result<Self, Error> {
        g::factor_value::<Self>(u)
    }
    fn convert(v: Self, from: &Unit, to: &Unit) -> Result<Self, Error> {
        g::convert(v, from, to)
    }
    fn convert_text(v: Self, from: &str, to: &str) -> Result<Self, Error> {
        g::convert_text(v, from, to)
    }
}

impl Val for f32 {
    fn of(u: &Unit) -> Result<Self, Error> {
        g::factor_value::<Self>(u)
    }
    fn factor(u: &Unit) -> Result<Self, Error> {
        g::factor_value::<Self>(u)
    }
    fn convert(v: Self, from: &Unit, to: &Unit) -> Result<Self, Error> {
        g::convert(v, from, to)
    }
    fn convert_text(v: Self, from: &str, to: &str) -> Result<Self, Error> {
        g::convert_text(v, from, to)
    }
}

/// A new record of this module.
fn record<'py>(
    py: Python<'py>,
    name: &str,
    args: impl pyo3::call::PyCallArgs<'py>,
) -> PyResult<Bound<'py, PyAny>> {
    py.import(crate::MODULE)?.getattr(name)?.call1(args)
}

/// Seven exponents of a slice input: through the buffer protocol when the buffer holds `int32`
/// items, else item by item (as a ctypes `c_int32 * 7`: fewer items are zero, more items fail).
fn seven(obj: &Bound<'_, PyAny>) -> PyResult<[i32; 7]> {
    let items: Vec<i32> = match PyBuffer::<i32>::get(obj) {
        Ok(buffer) => buffer.to_vec(obj.py())?,
        Err(_) => obj
            .try_iter()?
            .map(|item| item.and_then(|i| i.extract::<i32>()))
            .collect::<PyResult<_>>()?,
    };
    if items.len() > 7 {
        return Err(PyIndexError::new_err("too many initializers"));
    }
    let mut out = [0; 7];
    for (slot, item) in out.iter_mut().zip(items) {
        *slot = item;
    }
    Ok(out)
}

/// The integer fields of a unit record, read before the call.
#[derive(Clone, Copy)]
struct RawUnit {
    /// The exponents.
    exponents: [i32; 7],
    /// The power of pi.
    pi: i32,
    /// The factor numerator.
    factor_num: i128,
    /// The factor denominator.
    factor_den: i128,
    /// The offset numerator.
    offset_num: i128,
}

impl RawUnit {
    /// The fields of a unit record (any object with the fields of `Unit`).
    fn read(obj: &Bound<'_, PyAny>) -> PyResult<Self> {
        let exponents = seven(&obj.getattr("exponents")?)?;
        let pi = obj.getattr("pi")?.extract()?;
        let factor_num = obj.getattr("factor_num")?.extract()?;
        let factor_den = obj.getattr("factor_den")?.extract()?;
        let offset_num = obj.getattr("offset_num")?.extract()?;
        let _: i128 = obj.getattr("offset_den")?.extract()?;
        let _: f64 = obj.getattr("value")?.extract()?;
        Ok(Self {
            exponents,
            pi,
            factor_num,
            factor_den,
            offset_num,
        })
    }

    /// The core unit: an affine unit is an `InvalidInput` of `name`, as in the C layer.
    fn get(self, name: &'static str) -> Result<Unit, Error> {
        if self.offset_num != 0 {
            return Err(Error::InvalidInput {
                name,
                reason: AFFINE,
            });
        }
        let factor = rational::new(self.factor_num, self.factor_den)?;
        let [e0, e1, e2, e3, e4, e5, e6] = self.exponents;
        Unit::new(Dimension::new(e0, e1, e2, e3, e4, e5, e6), factor, self.pi)
    }
}

/// The two integers of a `Rational` record.
fn rational_in(obj: &Bound<'_, PyAny>) -> PyResult<(i128, i128)> {
    Ok((
        obj.getattr("num")?.extract()?,
        obj.getattr("den")?.extract()?,
    ))
}

/// The `Unit` record of a core unit in the float type `V`.
fn unit_out<'py, V: Val>(py: Python<'py>, u: &Unit) -> Out<Bound<'py, PyAny>> {
    let value: f64 = V::of(u)?.into();
    let exponents = PyTuple::new(py, u.dimension().exponents)?;
    let args = (
        exponents,
        u.pi(),
        u.factor().numer(),
        u.factor().denom(),
        u.offset().numer(),
        u.offset().denom(),
        value,
    );
    Ok(record(py, "Unit", args)?)
}

/// The `Rational` record of a core fraction.
fn rational_out(py: Python<'_>, r: Fraction) -> PyResult<Bound<'_, PyAny>> {
    record(py, "Rational", (r.numer(), r.denom()))
}

/// The `Conversion` record of a core conversion.
fn conversion_out<'py>(py: Python<'py>, c: &Conversion) -> PyResult<Bound<'py, PyAny>> {
    let ratio = rational_out(py, c.ratio())?;
    let zero = rational_out(py, c.zero())?;
    record(py, "Conversion", (ratio, c.pi(), zero))
}

/// The `Argument` record of a row of the signature table in the float type `V`.
fn argument_out<'py, V: Val>(py: Python<'py>, a: &Argument) -> Out<Bound<'py, PyAny>> {
    let unit = unit_out::<V>(py, &a.unit)?;
    let role = i32::from(a.role == Role::Output);
    let texts = (
        a.krate,
        a.function,
        a.variant,
        a.name,
        a.stated,
        a.expression,
    );
    let args = (
        texts.0, texts.1, texts.2, texts.3, texts.4, texts.5, role, unit,
    );
    Ok(record(py, "Argument", args)?)
}

/// Two `f64` and `_f32` Python functions over one generic inner function.
macro_rules! pair {
    ($n64:ident, $n32:ident, $inner:ident, $params:expr, ($($p:ident),*)) => {
        #[pyfunction]
        #[pyo3(signature = ($($p),*))]
        fn $n64(py: Python<'_>, $($p: &Bound<'_, PyAny>),*) -> PyResult<Py<PyAny>> {
            done(py, $inner::<f64>(py, $($p),*), $params)
        }
        #[pyfunction]
        #[pyo3(signature = ($($p),*))]
        fn $n32(py: Python<'_>, $($p: &Bound<'_, PyAny>),*) -> PyResult<Py<PyAny>> {
            done(py, $inner::<f32>(py, $($p),*), $params)
        }
    };
}

// Source module `algebra`.

/// `product(a, b)`.
fn product_of<V: Val>(
    py: Python<'_>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
) -> Out<Py<PyAny>> {
    let (a, b) = (RawUnit::read(a)?, RawUnit::read(b)?);
    let (a, b) = (a.get("a")?, b.get("b")?);
    let u = py.detach(|| algebra::product(&a, &b))?;
    Ok(unit_out::<V>(py, &u)?.unbind())
}
pair!(product, product_f32, product_of, &["a", "b", "out"], (a, b));

/// `quotient(a, b)`.
fn quotient_of<V: Val>(
    py: Python<'_>,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
) -> Out<Py<PyAny>> {
    let (a, b) = (RawUnit::read(a)?, RawUnit::read(b)?);
    let (a, b) = (a.get("a")?, b.get("b")?);
    let u = py.detach(|| algebra::quotient(&a, &b))?;
    Ok(unit_out::<V>(py, &u)?.unbind())
}
pair!(
    quotient,
    quotient_f32,
    quotient_of,
    &["a", "b", "out"],
    (a, b)
);

/// `power(u, k)`.
fn power_of<V: Val>(py: Python<'_>, u: &Bound<'_, PyAny>, k: &Bound<'_, PyAny>) -> Out<Py<PyAny>> {
    let (u, k): (RawUnit, i32) = (RawUnit::read(u)?, k.extract()?);
    let u = u.get("u")?;
    let r = py.detach(|| algebra::power(&u, k))?;
    Ok(unit_out::<V>(py, &r)?.unbind())
}
pair!(power, power_f32, power_of, &["u", "k", "out"], (u, k));

/// `root(u, n)`.
fn root_of<V: Val>(py: Python<'_>, u: &Bound<'_, PyAny>, n: &Bound<'_, PyAny>) -> Out<Py<PyAny>> {
    let (u, n): (RawUnit, i32) = (RawUnit::read(u)?, n.extract()?);
    let u = u.get("u")?;
    let r = py.detach(|| algebra::root(&u, n))?;
    Ok(unit_out::<V>(py, &r)?.unbind())
}
pair!(root, root_f32, root_of, &["u", "n", "out"], (u, n));

/// `factor_value(u)`.
fn factor_value_of<V: Val>(py: Python<'_>, u: &Bound<'_, PyAny>) -> Out<Py<PyAny>> {
    let u = RawUnit::read(u)?.get("u")?;
    let v: f64 = py.detach(|| V::factor(&u))?.into();
    Ok(v.into_pyobject(py)?.into_any().unbind())
}
pair!(
    factor_value,
    factor_value_f32,
    factor_value_of,
    &["u", "out"],
    (u)
);

/// `conversion(from_, to)`.
fn conversion_of<V: Val>(
    py: Python<'_>,
    from_: &Bound<'_, PyAny>,
    to: &Bound<'_, PyAny>,
) -> Out<Py<PyAny>> {
    let (from, to) = (RawUnit::read(from_)?, RawUnit::read(to)?);
    let (from, to) = (from.get("from")?, to.get("to")?);
    let c = py.detach(|| g::conversion(&from, &to))?;
    Ok(conversion_out(py, &c)?.unbind())
}
pair!(
    conversion,
    conversion_f32,
    conversion_of,
    &["from", "to", "out"],
    (from_, to)
);

// Source module `convert`.

/// `convert(value, from_, to)`.
fn convert_of<V: Val>(
    py: Python<'_>,
    value: &Bound<'_, PyAny>,
    from_: &Bound<'_, PyAny>,
    to: &Bound<'_, PyAny>,
) -> Out<Py<PyAny>> {
    let value: V = value.extract()?;
    let (from, to) = (RawUnit::read(from_)?, RawUnit::read(to)?);
    let (from, to) = (from.get("from")?, to.get("to")?);
    let v: f64 = py.detach(|| V::convert(value, &from, &to))?.into();
    Ok(v.into_pyobject(py)?.into_any().unbind())
}
pair!(
    convert,
    convert_f32,
    convert_of,
    &["value", "from", "to", "out"],
    (value, from_, to)
);

/// `convert_exact(value, from_, to)`.
fn convert_exact_of<V: Val>(
    py: Python<'_>,
    value: &Bound<'_, PyAny>,
    from_: &Bound<'_, PyAny>,
    to: &Bound<'_, PyAny>,
) -> Out<Py<PyAny>> {
    let (num, den) = rational_in(value)?;
    let (from, to) = (RawUnit::read(from_)?, RawUnit::read(to)?);
    let (from, to) = (from.get("from")?, to.get("to")?);
    let value = rational::new(num, den)?;
    let r = py.detach(|| g::convert_exact(value, &from, &to))?;
    Ok(rational_out(py, r)?.unbind())
}
pair!(
    convert_exact,
    convert_exact_f32,
    convert_exact_of,
    &["value", "from", "to", "out"],
    (value, from_, to)
);

// Source module `format`.

/// The bytes view of the first `len(buf)` bytes of a writable buffer, as a ctypes
/// `(c_uint8 * len(buf)).from_buffer(buf)` takes it.
fn byte_view(buf: &Bound<'_, PyAny>) -> PyResult<PyBuffer<u8>> {
    let py = buf.py();
    let view = py
        .import("builtins")?
        .getattr("memoryview")?
        .call1((buf,))?;
    if view.getattr("readonly")?.extract::<bool>()? {
        return Err(PyTypeError::new_err("underlying buffer is not writable"));
    }
    let n = buf.len()?;
    let bytes = view.call_method1("cast", ("B",))?;
    if bytes.len()? < n {
        return Err(PyValueError::new_err("Buffer size too small"));
    }
    let slice = py.import("builtins")?.getattr("slice")?.call1((0, n))?;
    PyBuffer::<u8>::get(&bytes.get_item(slice)?)
}

/// `format_base(d, buf)`: writes the text into `buf` and returns it.
fn format_base_of<V: Val>(
    py: Python<'_>,
    d: &Bound<'_, PyAny>,
    buf: &Bound<'_, PyAny>,
) -> Out<Py<PyAny>> {
    let [e0, e1, e2, e3, e4, e5, e6] = seven(d)?;
    let buffer = byte_view(buf)?;
    let mut bytes = buffer.to_vec(py)?;
    let dim = Dimension::new(e0, e1, e2, e3, e4, e5, e6);
    let text = py.detach(|| g::format_base(dim, &mut bytes).map(str::to_owned));
    buffer.copy_from_slice(py, &bytes)?;
    Ok(text?.into_pyobject(py)?.into_any().unbind())
}
pair!(
    format_base,
    format_base_f32,
    format_base_of,
    &["d", "buf", "buf_len", "out"],
    (d, buf)
);

/// `symbol_of(u)`.
fn symbol_of_of<V: Val>(py: Python<'_>, u: &Bound<'_, PyAny>) -> Out<Py<PyAny>> {
    let u = RawUnit::read(u)?.get("u")?;
    let s = py.detach(|| g::symbol_of(&u))?;
    Ok(s.into_pyobject(py)?.into_any().unbind())
}
pair!(symbol_of, symbol_of_f32, symbol_of_of, &["u", "out"], (u));

// Source module `lookup`.

/// `find_unit(symbol)`.
fn find_unit_of<V: Val>(py: Python<'_>, symbol: &Bound<'_, PyAny>) -> Out<Py<PyAny>> {
    let symbol: String = symbol.extract()?;
    let u = py.detach(|| g::find_unit(&symbol))?;
    Ok(unit_out::<V>(py, &u)?.unbind())
}
pair!(
    find_unit,
    find_unit_f32,
    find_unit_of,
    &["symbol", "symbol_len", "out"],
    (symbol)
);

/// `find_prefix(symbol)`.
fn find_prefix_of<V: Val>(py: Python<'_>, symbol: &Bound<'_, PyAny>) -> Out<Py<PyAny>> {
    let symbol: String = symbol.extract()?;
    let p: &Prefix = py.detach(|| g::find_prefix(&symbol))?;
    Ok(record(py, "Prefix", (p.symbol, p.name, p.exponent))?.unbind())
}
pair!(
    find_prefix,
    find_prefix_f32,
    find_prefix_of,
    &["symbol", "symbol_len", "out"],
    (symbol)
);

// Source module `parse`.

/// `parse_unit(text)`.
fn parse_unit_of<V: Val>(py: Python<'_>, text: &Bound<'_, PyAny>) -> Out<Py<PyAny>> {
    let text: String = text.extract()?;
    let u = py.detach(|| g::parse_unit(&text))?;
    Ok(unit_out::<V>(py, &u)?.unbind())
}
pair!(
    parse_unit,
    parse_unit_f32,
    parse_unit_of,
    &["text", "text_len", "out"],
    (text)
);

/// `convert_text(value, from_, to)`.
fn convert_text_of<V: Val>(
    py: Python<'_>,
    value: &Bound<'_, PyAny>,
    from_: &Bound<'_, PyAny>,
    to: &Bound<'_, PyAny>,
) -> Out<Py<PyAny>> {
    let value: V = value.extract()?;
    let (from, to): (String, String) = (from_.extract()?, to.extract()?);
    let v: f64 = py.detach(|| V::convert_text(value, &from, &to))?.into();
    Ok(v.into_pyobject(py)?.into_any().unbind())
}
pair!(
    convert_text,
    convert_text_f32,
    convert_text_of,
    &["value", "from", "from_len", "to", "to_len", "out"],
    (value, from_, to)
);

// Source module `signature`.

/// The C parameters of `arguments`.
const ARGUMENTS: &[&str] = &[
    "krate",
    "krate_len",
    "function",
    "function_len",
    "variant",
    "variant_len",
    "buf",
    "buf_cap",
    "count",
];

/// `arguments(krate, function, variant)`: a tuple of every row.
fn arguments_of<V: Val>(
    py: Python<'_>,
    krate: &Bound<'_, PyAny>,
    function: &Bound<'_, PyAny>,
    variant: &Bound<'_, PyAny>,
) -> Out<Py<PyAny>> {
    let k: String = krate.extract()?;
    let f: String = function.extract()?;
    let v: String = variant.extract()?;
    let rows = py.detach(|| g::arguments(&k, &f, &v))?;
    let items = rows
        .iter()
        .map(|r| argument_out::<V>(py, r))
        .collect::<Out<Vec<_>>>()?;
    Ok(PyTuple::new(py, items)?.into_any().unbind())
}
pair!(
    arguments,
    arguments_f32,
    arguments_of,
    ARGUMENTS,
    (krate, function, variant)
);

/// The C parameters of `find_argument`.
const FIND_ARGUMENT: &[&str] = &[
    "krate",
    "krate_len",
    "function",
    "function_len",
    "variant",
    "variant_len",
    "name",
    "name_len",
    "out",
];

/// `find_argument(krate, function, variant, name)`.
fn find_argument_of<V: Val>(
    py: Python<'_>,
    krate: &Bound<'_, PyAny>,
    function: &Bound<'_, PyAny>,
    variant: &Bound<'_, PyAny>,
    name: &Bound<'_, PyAny>,
) -> Out<Py<PyAny>> {
    let k: String = krate.extract()?;
    let f: String = function.extract()?;
    let v: String = variant.extract()?;
    let n: String = name.extract()?;
    let row = py.detach(|| g::find_argument(&k, &f, &v, &n))?;
    Ok(argument_out::<V>(py, row)?.unbind())
}
pair!(
    find_argument,
    find_argument_f32,
    find_argument_of,
    FIND_ARGUMENT,
    (krate, function, variant, name)
);

/// `check_argument(argument, unit)`: the unit of the row is read as the C layer reads it.
fn check_argument_of<V: Val>(
    py: Python<'_>,
    argument: &Bound<'_, PyAny>,
    unit: &Bound<'_, PyAny>,
) -> Out<Py<PyAny>> {
    let (a, u) = (
        RawUnit::read(&argument.getattr("unit")?)?,
        RawUnit::read(unit)?,
    );
    let (a, u) = (a.get("argument")?, u.get("unit")?);
    let row = Argument {
        krate: "",
        function: "",
        variant: "",
        role: Role::Input,
        name: "",
        stated: "",
        expression: "",
        unit: a,
    };
    let c = py.detach(|| g::check_argument(&row, &u))?;
    Ok(conversion_out(py, &c)?.unbind())
}
pair!(
    check_argument,
    check_argument_f32,
    check_argument_of,
    &["argument", "unit", "out"],
    (argument, unit)
);

/// The function of the bulk table of a name (text) or an id (integer).
fn bulk_entry(function: &Bound<'_, PyAny>) -> PyResult<&'static g::bulk::BulkFunction> {
    let found = if let Ok(name) = function.extract::<String>() {
        g::bulk::BULK_FUNCTIONS.iter().find(|f| f.name == name)
    } else {
        let id = function.extract::<u32>()?;
        g::bulk::BULK_FUNCTIONS.iter().find(|f| f.id == id)
    };
    found.ok_or_else(|| PyValueError::new_err("unknown bulk function"))
}

/// The id, the number of inputs and the number of results of a bulk function, by name.
///
/// Raises `ValueError` when the name is not in the table of bulk functions.
///
/// # References
///
/// A bulk call has no formula of its own. Each row uses the plain function of the table
/// (`convert`, `convert_u`, `factor_value`); the sources of each are in the `# References` of its
/// Rust doc and in `spec/convert.yaml`, `spec/uncertain.yaml` and `spec/algebra.yaml`.
#[pyfunction]
fn bulk_shape(name: &str) -> PyResult<(u32, usize, usize)> {
    let entry = g::bulk::BULK_FUNCTIONS
        .iter()
        .find(|f| f.name == name)
        .ok_or_else(|| PyValueError::new_err(format!("unknown bulk function: {name}")))?;
    Ok((entry.id, entry.inputs.len(), entry.outputs.len()))
}

/// Run a bulk function on many rows with one call; the interpreter lock is released during it.
///
/// `function` is a name or an id; `inputs` and `outputs` are sequences of objects with the buffer
/// protocol (`float64` items); `status` is a buffer of `int32` items, one for each row. A bad row
/// has NaN results and a status that is not 0. An input of length 1 is used for every row. An
/// error in the call itself raises `ValueError` before a value is written.
///
/// # References
///
/// A bulk call has no formula of its own. Each row uses the plain function of the table
/// (`convert`, `convert_u`, `factor_value`); the sources of each are in the `# References` of its
/// Rust doc and in `spec/convert.yaml`, `spec/uncertain.yaml` and `spec/algebra.yaml`.
#[pyfunction]
fn call_batch(
    py: Python<'_>,
    function: &Bound<'_, PyAny>,
    inputs: &Bound<'_, PyAny>,
    outputs: &Bound<'_, PyAny>,
    status: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let entry = bulk_entry(function)?;
    let columns = inputs
        .try_iter()?
        .map(|c| PyBuffer::<f64>::get(&c?)?.to_vec(py))
        .collect::<PyResult<Vec<Vec<f64>>>>()?;
    let targets = outputs
        .try_iter()?
        .map(|c| PyBuffer::<f64>::get(&c?))
        .collect::<PyResult<Vec<_>>>()?;
    let status_buffer = PyBuffer::<i32>::get(status)?;
    let mut results = targets
        .iter()
        .map(|b| b.to_vec(py))
        .collect::<PyResult<Vec<Vec<f64>>>>()?;
    let mut codes = status_buffer.to_vec(py)?;
    let id = entry.id;
    let run = py.detach(|| {
        let ins: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
        let mut outs: Vec<&mut [f64]> = results.iter_mut().map(Vec::as_mut_slice).collect();
        g::bulk::call_batch(id, &ins, &mut outs, &mut codes)
    });
    run.map_err(|e| PyValueError::new_err(format!("bulk call: {e:?}")))?;
    for (target, values) in targets.iter().zip(&results) {
        target.copy_from_slice(py, values)?;
    }
    status_buffer.copy_from_slice(py, &codes)
}

/// Adds the record classes and every public function to the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let make = py.import("dataclasses")?.getattr("make_dataclass")?;
    for (name, fields) in RECORDS {
        let kwargs = pyo3::types::PyDict::new(py);
        kwargs.set_item("frozen", true)?;
        kwargs.set_item("module", crate::MODULE)?;
        let cls = make.call((name, fields.to_vec()), Some(&kwargs))?;
        cls.setattr("__doc__", format!("Record {name} of the library."))?;
        m.add(name, cls)?;
    }
    let builtins = py.import("builtins")?;
    let bases = PyTuple::new(py, [builtins.getattr("OSError")?])?;
    let ns = pyo3::types::PyDict::new(py);
    ns.set_item("__module__", crate::MODULE)?;
    ns.set_item("__doc__", "The selected C library could not be loaded.")?;
    let missing = builtins
        .getattr("type")?
        .call1(("LibraryNotFoundError", bases, ns))?;
    m.add("LibraryNotFoundError", missing)?;
    macro_rules! add {
        ($($f:ident),*) => { $(m.add_function(wrap_pyfunction!($f, m)?)?;)* };
    }
    add!(
        product,
        product_f32,
        quotient,
        quotient_f32,
        power,
        power_f32,
        root,
        root_f32
    );
    add!(factor_value, factor_value_f32, conversion, conversion_f32);
    add!(convert, convert_f32, convert_exact, convert_exact_f32);
    add!(format_base, format_base_f32, symbol_of, symbol_of_f32);
    add!(find_unit, find_unit_f32, find_prefix, find_prefix_f32);
    add!(parse_unit, parse_unit_f32, convert_text, convert_text_f32);
    add!(arguments, arguments_f32, find_argument, find_argument_f32);
    add!(check_argument, check_argument_f32);
    add!(bulk_shape, call_batch);
    Ok(())
}
