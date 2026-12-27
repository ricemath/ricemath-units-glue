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
from collections.abc import Callable
from typing import Any, cast

CALL_ERRORS = {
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


def call_batch(
    function: str | int,
    inputs: object,
    outputs: object,
    status: object,
    **options: object,
) -> tuple[Any, ...] | None:
    """Run a bulk function on many rows with one call; the interpreter lock is released.

    `function` is a name or an id. `inputs`, `outputs` and `status` hold objects with the buffer
    protocol: `float64` columns and an `int32` status, one for each row. A bad row has NaN
    results and a status that is not 0. An input of length 1 is used for every row. An error in
    the call itself raises `ValueError` and nothing is written.

    Optional keywords ask for statistics, computed by the library in the same pass: `summary=True`,
    `limits=[...]`, `histogram=(low, high, bins)`, `groups=` (the group number of each row of the
    whole file) and `values=False` (statistics only: `outputs` and `status` may be `None`).
    `first_row` is the number of the first row of this call in the whole file. `stats=` takes the
    tuple returned by the call before, so that the statistics continue over chunks. With a
    keyword the call returns a tuple with one `ColumnStatistics` for each result column (it has
    `merge`); with none it returns `None` and the bits are those of a call without statistics.
    The statistics describe the results of the formula, not the uncertainty of the inputs; a
    failed row is counted and left out; a percentile from a histogram is a range between two bin
    edges.

    A bulk call has no formula of its own. Each row uses the plain function of the table
    (`convert`, `convert_u`, `factor_value`); the sources of each are in the `# References` of
    its Rust doc and in `spec/convert.yaml`, `spec/uncertain.yaml` and `spec/algebra.yaml`.
    The statistics cite Welford (1962), doi:10.1080/00401706.1962.10490022, and Chan, Golub and
    LeVeque (1983), doi:10.1080/00031305.1983.10483115 (locator missing, read none).
    """
    summary = options.get("summary", False)
    limits = options.get("limits")
    histogram = options.get("histogram")
    groups = options.get("groups")
    values = options.get("values", True)
    first_row = cast("int", options.get("first_row", 0))
    stats = options.get("stats")
    library = _library()
    if isinstance(function, str):
        identifier, n_in, n_out = bulk_shape(function)
    else:
        identifier = function
        n_in, n_out = _shape_of(library.rm_unitsglue_bulk_shape(function))
    ins = [*cast("list[object]", inputs)]
    wants = bool(
        summary or limits or histogram is not None or groups is not None or stats is not None
    )
    if wants or not values or first_row:
        return _call_with_statistics(
            (identifier, n_in, n_out),
            ins,
            (outputs, status),
            {"summary": summary, "limits": limits, "histogram": histogram, "groups": groups},
            (values, first_row, stats),
        )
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
        raise ValueError(CALL_ERRORS.get(code, "bulk call failed"))
    return None


def _call_with_statistics(
    shape: tuple[int, int, int],
    ins: list[object],
    stored: tuple[object, object],
    options: dict[str, object],
    run: tuple[object, int, object],
) -> tuple[Any, ...]:
    """Call `call_batch` with statistics (the library does all the counting)."""
    _bulk_stats = importlib.import_module("._bulk_stats", __package__)
    identifier, n_in, n_out = shape
    values, first_row, previous = run
    if len(ins) != n_in:
        message = f"the function takes {n_in} inputs and {n_out} results"
        raise ValueError(message)
    in_cols = [_column(c, ct.c_double, "d") for c in ins]
    out_cols = None
    code_col = None
    rows = max((n for _, n, _ in in_cols if n != 1), default=1)
    if values:
        outs = [*cast("list[object]", stored[0])]
        if len(outs) != n_out:
            message = f"the function takes {n_in} inputs and {n_out} results"
            raise ValueError(message)
        out_cols = [_column(c, ct.c_double, "d") for c in outs]
        code_col = _column(stored[1], ct.c_int32, "i")
        rows = code_col[1]
        if not (code_col[2] and all(w for *_, w in out_cols)):
            message = "outputs and status must be writable buffers"
            raise ValueError(message)
    if previous is not None:
        statistics = cast("tuple[Any, ...]", previous)
        if len(statistics) != n_out:
            message = "stats must hold one object for each result"
            raise ValueError(message)
        if options["groups"] is not None:
            for item in statistics:
                item.set_groups(options["groups"])
    else:
        statistics = _bulk_stats.make_statistics(n_out, options)
    _bulk_stats.run_with_statistics(
        (identifier, n_in, n_out), (in_cols, out_cols, code_col), (rows, first_row), statistics
    )
    return statistics


def call_array(
    name: str,
    inputs: object,
    **options: object,
) -> tuple[Any, ...]:
    """Run a bulk function on lists, NumPy arrays or pandas columns.

    Returns the tuple of result arrays and the `int32` status array. A bad row has NaN results
    and a status that is not 0. NumPy is an optional extra (`pip install
    'pyrmathunitsglue[numpy]'`) imported only here; without it an `ImportError` names the extra.
    An unknown name raises `ValueError` and nothing is written.

    The keywords of `call_batch` ask for statistics: with one of them the return value is
    `(results, status, stats)`, where `stats` has one `ColumnStatistics` for each result column;
    with `values=False` the results and the status are `None` and no result array is made.
    With no keyword the return value is `(results, status)` as before. The statistics describe
    the results of the formula, not the uncertainty of the inputs; a failed row is counted and
    left out; a percentile from a histogram is a range between two bin edges.

    A bulk call has no formula of its own. Each row uses the plain function of the table
    (`convert`, `convert_u`, `factor_value`); the sources of each are in the `# References` of
    its Rust doc and in `spec/convert.yaml`, `spec/uncertain.yaml` and `spec/algebra.yaml`.
    """
    summary = options.get("summary", False)
    limits = options.get("limits")
    histogram = options.get("histogram")
    groups = options.get("groups")
    values = options.get("values", True)
    first_row = cast("int", options.get("first_row", 0))
    stats = options.get("stats")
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
    options = {"summary": summary, "limits": limits, "histogram": histogram, "groups": groups}
    wants = bool(summary or limits or histogram is not None or groups is not None)
    if wants or not values or first_row or stats is not None:
        results = tuple(numpy.zeros(rows, dtype=numpy.float64) for _ in range(n_out))
        status = numpy.zeros(rows, dtype=numpy.int32)
        found = _call_with_statistics(
            (identifier, n_in, n_out),
            cast("list[object]", columns),
            (results, status),
            options,
            (values, first_row, stats),
        )
        return (results, status, found) if values else (None, None, found)
    results = tuple(numpy.zeros(rows, dtype=numpy.float64) for _ in range(n_out))
    status = numpy.zeros(rows, dtype=numpy.int32)
    package.call_batch(identifier, columns, results, status)
    return results, status


def _plain_signature(function: object, *names: str) -> None:
    """Show the signature of the compiled module (names only), so both forms agree."""
    parameters = [inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD) for n in names]
    vars(function)["__signature__"] = inspect.Signature(parameters)


_plain_signature(bulk_shape, "name")


def _keyword_signature(function: object, *names: str) -> None:
    """Show the named positional parameters and the statistics keywords, as before `**options`."""
    keywords = {
        "summary": False,
        "limits": None,
        "histogram": None,
        "groups": None,
        "values": True,
        "first_row": 0,
        "stats": None,
    }
    parameters = [inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD) for n in names]
    parameters += [
        inspect.Parameter(k, inspect.Parameter.KEYWORD_ONLY, default=d) for k, d in keywords.items()
    ]
    vars(function)["__signature__"] = inspect.Signature(parameters)


_keyword_signature(call_batch, "function", "inputs", "outputs", "status")
_keyword_signature(call_array, "name", "inputs")


def with_statistics(plain: Callable[..., object]) -> Callable[..., object]:
    """Return a `call_batch` that takes the statistics keywords; the plain one runs without them."""

    def call(
        function: str | int, inputs: object, outputs: object, status: object, **kw: object
    ) -> object:
        if kw:
            return call_batch(function, inputs, outputs, status, **cast("dict[str, Any]", kw))
        return plain(function, inputs, outputs, status)

    call.__doc__ = call_batch.__doc__
    vars(call)["__wrapped__"] = call_batch  # signature shown to inspect
    return call
