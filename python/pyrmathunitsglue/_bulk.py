# Copyright (c) 2026 Kevin J. Rice
"""Bulk calls: one call into the library for a whole array (ctypes form and `call_array`).

A bulk call has no formula of its own. Each row uses the plain function of the table
(`convert`, `convert_u`, `factor_value`); the sources of each plain function are in the
`# References` of its Rust doc and in `spec/convert.yaml`, `spec/uncertain.yaml` and
`spec/algebra.yaml`.
"""

import ctypes as ct
from typing import Any

_CALL_ERRORS = {
    -1: "unknown bulk function",
    -2: "wrong number of input columns",
    -3: "wrong number of output columns",
    -4: "a column has a wrong length",
    -5: "a null pointer",
}
NUMPY_HINT = "call_array needs NumPy: install the extra with pip install 'pyrmathunitsglue[numpy]'"


def bulk_shape(name: str) -> tuple[int, int, int]:
    """Return the id, the number of inputs and the number of results of a bulk function.

    Raises `ValueError` when the name is not in the table. The C lookup is
    `rm_unitsglue_bulk_find`. A bulk call has no formula of its own; each row uses the plain
    function (sources: the `# References` of the Rust doc, `spec/convert.yaml`,
    `spec/uncertain.yaml`, `spec/algebra.yaml`).
    """
    from ._native import LIB  # noqa: PLC0415  (the library loads on the first call)

    raw = name.encode()
    found = LIB.rm_unitsglue_bulk_find(raw, len(raw))
    if found < 0:
        message = f"unknown bulk function: {name}"
        raise ValueError(message)
    shape = LIB.rm_unitsglue_bulk_shape(found)
    return found, shape & 255, shape >> 8


def _column(buffer: Any, kind: type) -> tuple[Any, int]:  # noqa: ANN401
    """Return a ctypes array over the buffer (a copy when it is read only) and its length."""
    view = memoryview(buffer)
    if view.ndim != 1 or view.format != kind._type_._type_:  # noqa: SLF001
        message = f"a column must be a one-dimensional buffer of format {kind._type_._type_!r}"  # noqa: SLF001
        raise TypeError(message)
    array = (kind._type_ * view.shape[0]).from_buffer_copy(view) if view.readonly else (
        (kind._type_ * view.shape[0]).from_buffer(view)
    )
    return array, view.shape[0]


def call_batch(function: str | int, inputs: Any, outputs: Any, status: Any) -> None:  # noqa: ANN401
    """Run a bulk function on many rows with one call; the interpreter lock is released.

    `function` is a name or an id. `inputs`, `outputs` and `status` hold objects with the buffer
    protocol: `float64` columns and an `int32` status, one for each row. A bad row has NaN
    results and a status that is not 0. An input of length 1 is used for every row. An error in
    the call itself raises `ValueError` and nothing is written.

    A bulk call has no formula of its own. Each row uses the plain function of the table
    (`convert`, `convert_u`, `factor_value`); the sources of each are in the `# References` of
    its Rust doc and in `spec/convert.yaml`, `spec/uncertain.yaml` and `spec/algebra.yaml`.
    """
    from ._native import LIB  # noqa: PLC0415

    identifier, n_in, n_out = bulk_shape(function) if isinstance(function, str) else (
        function,
        *divmod_shape(LIB.rm_unitsglue_bulk_shape(function)),
    )
    ins, outs = list(inputs), list(outputs)
    if len(ins) != n_in or len(outs) != n_out:
        message = f"the function takes {n_in} inputs and {n_out} results"
        raise ValueError(message)
    double, integer = ct.c_double, ct.c_int32
    in_cols = [_column(c, double * 0) for c in ins]
    out_cols = [_column(c, double * 0) for c in outs]
    code_col, rows = _column(status, integer * 0)
    if any(c.readonly for c in map(memoryview, [*outs, status])):
        message = "outputs and status must be writable buffers"
        raise ValueError(message)
    in_ptrs = (ct.c_void_p * max(n_in, 1))(*(ct.addressof(a) for a, _ in in_cols))
    in_lens = (ct.c_size_t * max(n_in, 1))(*(n for _, n in in_cols))
    out_ptrs = (ct.c_void_p * max(n_out, 1))(*(ct.addressof(a) for a, _ in out_cols))
    # ctypes releases the interpreter lock for the whole foreign call (CFUNCTYPE).
    code = LIB.rm_unitsglue_call_batch(
        identifier, rows, in_ptrs, in_lens, out_ptrs, ct.addressof(code_col),
    )
    if code != 0:
        raise ValueError(_CALL_ERRORS.get(code, "bulk call failed"))


def divmod_shape(shape: int) -> tuple[int, int]:
    """Split the shape code of the C library into the inputs and the results."""
    if shape < 0:
        message = "unknown bulk function"
        raise ValueError(message)
    return shape & 255, shape >> 8


def call_array(name: str, inputs: Any) -> tuple[tuple[Any, ...], Any]:  # noqa: ANN401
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
        import numpy as np  # noqa: PLC0415
    except ImportError as error:
        raise ImportError(NUMPY_HINT) from error
    from . import bulk_shape as shape_of, call_batch as run  # noqa: PLC0415

    identifier, n_in, n_out = shape_of(name)
    columns = [np.ascontiguousarray(np.asarray(c, dtype=np.float64)) for c in inputs]
    if len(columns) != n_in or any(c.ndim != 1 for c in columns):
        message = f"{name} takes {n_in} one-dimensional inputs"
        raise ValueError(message)
    rows = max((len(c) for c in columns if len(c) != 1), default=1)
    results = tuple(np.zeros(rows, dtype=np.float64) for _ in range(n_out))
    status = np.zeros(rows, dtype=np.int32)
    run(identifier, columns, results, status)
    return results, status
