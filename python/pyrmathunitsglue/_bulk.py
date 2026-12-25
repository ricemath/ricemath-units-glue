# Copyright (c) 2026 Kevin J. Rice
"""Bulk calls: one call into the library for a whole array (ctypes form and `call_array`).

A bulk call has no formula of its own. Each row uses the plain function of the table
(`convert`, `convert_u`, `factor_value`); the sources of each plain function are in the
`# References` of its Rust doc and in `spec/convert.yaml`, `spec/uncertain.yaml` and
`spec/algebra.yaml`.
"""

import ctypes as ct
import importlib
import inspect
from typing import Any, cast

_CALL_ERRORS = {
    -1: "unknown bulk function",
    -2: "wrong number of input columns",
    -3: "wrong number of output columns",
    -4: "a column has a wrong length",
    -5: "a null pointer",
}
NUMPY_HINT = "call_array needs NumPy: install the extra with pip install 'pyrmathunitsglue[numpy]'"


def _library() -> ct.CDLL:
    """Return the loaded C library (loaded on the first call; the compiled wheel has none)."""
    return cast("ct.CDLL", importlib.import_module("._native", __package__).LIB)


def _shape_of(shape: int) -> tuple[int, int]:
    """Split the shape code of the C library into the inputs and the results."""
    if shape < 0:
        message = "unknown bulk function"
        raise ValueError(message)
    return shape & 255, shape >> 8


def bulk_shape(name: str) -> tuple[int, int, int]:
    """Return the id, the number of inputs and the number of results of a bulk function.

    Raises `ValueError` when the name is not in the table. The C lookup is
    `rm_unitsglue_bulk_find`. A bulk call has no formula of its own; each row uses the plain
    function (sources: the `# References` of the Rust doc, `spec/convert.yaml`,
    `spec/uncertain.yaml`, `spec/algebra.yaml`).
    """
    library = _library()
    raw = name.encode()
    found = library.rm_unitsglue_bulk_find(raw, len(raw))
    if found < 0:
        message = f"unknown bulk function: {name}"
        raise ValueError(message)
    return found, *_shape_of(library.rm_unitsglue_bulk_shape(found))


def _column(
    buffer: object, item: type[ct.c_double] | type[ct.c_int32], code: str
) -> tuple[ct.Array[Any], int, bool]:
    """Return a ctypes array over the buffer (a copy when read only), its length, writable."""
    view = memoryview(cast("bytes", buffer))
    if view.ndim != 1 or view.format != code:
        message = f"a column must be a one-dimensional buffer of format {code!r}"
        raise TypeError(message)
    length = len(view)
    array_type = item * length
    if view.readonly:
        return array_type.from_buffer_copy(view), length, False
    return array_type.from_buffer(view), length, True


def call_batch(function: str | int, inputs: object, outputs: object, status: object) -> None:
    """Run a bulk function on many rows with one call; the interpreter lock is released.

    `function` is a name or an id. `inputs`, `outputs` and `status` hold objects with the buffer
    protocol: `float64` columns and an `int32` status, one for each row. A bad row has NaN
    results and a status that is not 0. An input of length 1 is used for every row. An error in
    the call itself raises `ValueError` and nothing is written.

    A bulk call has no formula of its own. Each row uses the plain function of the table
    (`convert`, `convert_u`, `factor_value`); the sources of each are in the `# References` of
    its Rust doc and in `spec/convert.yaml`, `spec/uncertain.yaml` and `spec/algebra.yaml`.
    """
    library = _library()
    if isinstance(function, str):
        identifier, n_in, n_out = bulk_shape(function)
    else:
        identifier = function
        n_in, n_out = _shape_of(library.rm_unitsglue_bulk_shape(function))
    ins = [*cast("list[object]", inputs)]
    outs = [*cast("list[object]", outputs)]
    if len(ins) != n_in or len(outs) != n_out:
        message = f"the function takes {n_in} inputs and {n_out} results"
        raise ValueError(message)
    in_cols = [_column(c, ct.c_double, "d") for c in ins]
    out_cols = [_column(c, ct.c_double, "d") for c in outs]
    code_col, rows, code_writable = _column(status, ct.c_int32, "i")
    if not (code_writable and all(w for *_, w in out_cols)):
        message = "outputs and status must be writable buffers"
        raise ValueError(message)
    in_ptrs = (ct.c_void_p * max(n_in, 1))(*(ct.addressof(a) for a, _, _ in in_cols))
    in_lens = (ct.c_size_t * max(n_in, 1))(*(n for _, n, _ in in_cols))
    out_ptrs = (ct.c_void_p * max(n_out, 1))(*(ct.addressof(a) for a, _, _ in out_cols))
    # ctypes releases the interpreter lock for the whole foreign call (a CFUNCTYPE prototype).
    code = library.rm_unitsglue_call_batch(
        identifier,
        rows,
        in_ptrs,
        in_lens,
        out_ptrs,
        ct.addressof(code_col),
    )
    if code != 0:
        raise ValueError(_CALL_ERRORS.get(code, "bulk call failed"))


def call_array(name: str, inputs: object) -> tuple[tuple[object, ...], object]:
    """Run a bulk function on lists, NumPy arrays or pandas columns.

    Returns the tuple of result arrays and the `int32` status array. A bad row has NaN results
    and a status that is not 0. NumPy is an optional extra (`pip install
    'pyrmathunitsglue[numpy]'`) imported only here; without it an `ImportError` names the extra.
    An unknown name raises `ValueError` and nothing is written.

    A bulk call has no formula of its own. Each row uses the plain function of the table
    (`convert`, `convert_u`, `factor_value`); the sources of each are in the `# References` of
    its Rust doc and in `spec/convert.yaml`, `spec/uncertain.yaml` and `spec/algebra.yaml`.
    """
    try:
        numpy = importlib.import_module("numpy")
    except ImportError as error:
        raise ImportError(NUMPY_HINT) from error
    package = importlib.import_module(__package__ or "pyrmathunitsglue")
    identifier, n_in, n_out = package.bulk_shape(name)
    columns = [
        numpy.ascontiguousarray(numpy.asarray(c, dtype=numpy.float64))
        for c in cast("list[object]", inputs)
    ]
    if len(columns) != n_in or any(c.ndim != 1 for c in columns):
        message = f"{name} takes {n_in} one-dimensional inputs"
        raise ValueError(message)
    rows = max((len(c) for c in columns if len(c) != 1), default=1)
    results = tuple(numpy.zeros(rows, dtype=numpy.float64) for _ in range(n_out))
    status = numpy.zeros(rows, dtype=numpy.int32)
    package.call_batch(identifier, columns, results, status)
    return results, status


def _plain_signature(function: object, *names: str) -> None:
    """Show the signature of the compiled module (names only), so both forms agree."""
    parameters = [inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD) for n in names]
    vars(function)["__signature__"] = inspect.Signature(parameters)


_plain_signature(bulk_shape, "name")
_plain_signature(call_batch, "function", "inputs", "outputs", "status")
