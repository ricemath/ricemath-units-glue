# Copyright (c) 2026 Kevin J. Rice
"""Unit algebra, conversion, text, and signature operations over the C library."""

from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Sequence
    from dataclasses import dataclass as _dataclass
    from enum import IntEnum as _IntEnum
    from fractions import Fraction as _Fraction
    from typing import overload as _overload

    import numpy as np

    # Declared for type checkers only: at run time _errors loads the C library (ctypes layer),
    # which the wheel does not hold, so the run-time names come from the backend below.
    class ErrorKind(_IntEnum):
        """Error kinds of the binding, in status order from 0."""

        Ok = 0
        InvalidInput = 1
        Syntax = 2
        UnknownUnit = 3
        PrefixNotAllowed = 4
        AffineInCompound = 5
        DimensionMismatch = 6
        NoValue = 7
        NullPointer = 8
        Panic = 9
        UnknownError = 10

    class UnitsGlueError(Exception):
        """Base error of the binding."""

        status: int
        kind: ErrorKind | int
        kind_name: str
        name: str
        reason: str
        position: int | None

    __all__ = [
        "AffineInCompoundError",
        "Argument",
        "Conversion",
        "DimensionMismatchError",
        "ErrorKind",
        "InvalidInputError",
        "LibraryNotFoundError",
        "Measured",
        "NoValueError",
        "NullPointerError",
        "PanicError",
        "Prefix",
        "PrefixNotAllowedError",
        "Rational",
        "TableResult",
        "Unit",
        "UnitSyntaxError",
        "UnitsGlueError",
        "UnknownErrorError",
        "UnknownUnitError",
        "arguments",
        "arguments_f32",
        "bulk_shape",
        "call_array",
        "call_batch",
        "check_argument",
        "check_argument_f32",
        "conversion",
        "conversion_f32",
        "convert",
        "convert_exact",
        "convert_exact_f32",
        "convert_f32",
        "convert_table",
        "convert_text",
        "convert_text_f32",
        "factor_value",
        "factor_value_f32",
        "find_argument",
        "find_argument_f32",
        "find_prefix",
        "find_prefix_f32",
        "find_unit",
        "find_unit_f32",
        "format_base",
        "format_base_f32",
        "parse_unit",
        "parse_unit_f32",
        "power",
        "power_f32",
        "product",
        "product_f32",
        "quotient",
        "quotient_f32",
        "root",
        "root_f32",
        "symbol_of",
        "symbol_of_f32",
    ]

    __version__: str

    class LibraryNotFoundError(OSError):
        """Error LibraryNotFoundError of the binding."""

    class InvalidInputError(UnitsGlueError, ValueError):
        """Error InvalidInputError of the binding."""

    class UnitSyntaxError(UnitsGlueError, ValueError):
        """Error UnitSyntaxError of the binding."""

    class UnknownUnitError(UnitsGlueError, ValueError):
        """Error UnknownUnitError of the binding."""

    class PrefixNotAllowedError(UnitsGlueError, ValueError):
        """Error PrefixNotAllowedError of the binding."""

    class AffineInCompoundError(UnitsGlueError, ValueError):
        """Error AffineInCompoundError of the binding."""

    class DimensionMismatchError(UnitsGlueError, ValueError):
        """Error DimensionMismatchError of the binding."""

    class NoValueError(UnitsGlueError, ArithmeticError):
        """Error NoValueError of the binding."""

    class NullPointerError(UnitsGlueError, ValueError):
        """Error NullPointerError of the binding."""

    class PanicError(UnitsGlueError, ValueError):
        """Error PanicError of the binding."""

    class UnknownErrorError(UnitsGlueError, ValueError):
        """Error UnknownErrorError of the binding."""

    @_dataclass(frozen=True)
    class Rational:
        """Record Rational of the C library."""

        num: int
        den: int

    @_dataclass(frozen=True)
    class Unit:
        """Record Unit of the C library."""

        exponents: tuple[int, ...]
        pi: int
        factor_num: int
        factor_den: int
        offset_num: int
        offset_den: int
        value: float

    @_dataclass(frozen=True)
    class Conversion:
        """Record Conversion of the C library."""

        ratio: Rational
        pi: int
        zero: Rational

    def product(a: Unit, b: Unit) -> Unit:
        """Call the C function rm_unitsglue_product."""
        ...

    def product_f32(a: Unit, b: Unit) -> Unit:
        """Call the C function rm_unitsglue_product_f32."""
        ...

    def quotient(a: Unit, b: Unit) -> Unit:
        """Call the C function rm_unitsglue_quotient."""
        ...

    def quotient_f32(a: Unit, b: Unit) -> Unit:
        """Call the C function rm_unitsglue_quotient_f32."""
        ...

    def power(u: Unit, k: int) -> Unit:
        """Call the C function rm_unitsglue_power."""
        ...

    def power_f32(u: Unit, k: int) -> Unit:
        """Call the C function rm_unitsglue_power_f32."""
        ...

    def root(u: Unit, n: int) -> Unit:
        """Call the C function rm_unitsglue_root."""
        ...

    def root_f32(u: Unit, n: int) -> Unit:
        """Call the C function rm_unitsglue_root_f32."""
        ...

    def factor_value(u: Unit) -> float:
        """Call the C function rm_unitsglue_factor_value."""
        ...

    def factor_value_f32(u: Unit) -> float:
        """Call the C function rm_unitsglue_factor_value_f32."""
        ...

    def conversion(from_: Unit, to: Unit) -> Conversion:
        """Call the C function rm_unitsglue_conversion."""
        ...

    def conversion_f32(from_: Unit, to: Unit) -> Conversion:
        """Call the C function rm_unitsglue_conversion_f32."""
        ...

    @_dataclass(frozen=True)
    class Measured:
        """A value with its standard deviation, in the unit of the value."""

        nominal: float
        std_dev: float

    @_overload
    def convert(value: float | _Fraction, from_: Unit, to: Unit) -> float: ...
    @_overload
    def convert(value: np.float32, from_: Unit, to: Unit) -> np.float32: ...
    @_overload
    def convert(value: Measured, from_: Unit, to: Unit) -> Measured: ...
    def convert(
        value: float | _Fraction | np.float32 | Measured, from_: Unit, to: Unit
    ) -> float | np.float32 | Measured:
        """Call the C function rm_unitsglue_convert."""
        raise NotImplementedError

    def convert_f32(value: float, from_: Unit, to: Unit) -> float:
        """Call the C function rm_unitsglue_convert_f32."""
        ...

    def convert_exact(value: Rational, from_: Unit, to: Unit) -> Rational:
        """Call the C function rm_unitsglue_convert_exact."""
        ...

    def convert_exact_f32(value: Rational, from_: Unit, to: Unit) -> Rational:
        """Call the C function rm_unitsglue_convert_exact_f32."""
        ...

    @_dataclass(frozen=True)
    class Prefix:
        """Record Prefix of the C library."""

        symbol: str
        name: str
        exponent: int

    @_dataclass(frozen=True)
    class Argument:
        """Record Argument of the C library."""

        krate: str
        function: str
        variant: str
        name: str
        stated: str
        expression: str
        role: int
        unit: Unit

    def format_base(d: tuple[int, ...], buf: bytearray) -> str:
        """Call the C function rm_unitsglue_format_base."""
        ...

    def format_base_f32(d: tuple[int, ...], buf: bytearray) -> str:
        """Call the C function rm_unitsglue_format_base_f32."""
        ...

    def symbol_of(u: Unit) -> str:
        """Call the C function rm_unitsglue_symbol_of."""
        ...

    def symbol_of_f32(u: Unit) -> str:
        """Call the C function rm_unitsglue_symbol_of_f32."""
        ...

    def find_unit(symbol: str) -> Unit:
        """Call the C function rm_unitsglue_find_unit."""
        ...

    def find_unit_f32(symbol: str) -> Unit:
        """Call the C function rm_unitsglue_find_unit_f32."""
        ...

    def find_prefix(symbol: str) -> Prefix:
        """Call the C function rm_unitsglue_find_prefix."""
        ...

    def find_prefix_f32(symbol: str) -> Prefix:
        """Call the C function rm_unitsglue_find_prefix_f32."""
        ...

    def parse_unit(text: str) -> Unit:
        """Call the C function rm_unitsglue_parse_unit."""
        ...

    def parse_unit_f32(text: str) -> Unit:
        """Call the C function rm_unitsglue_parse_unit_f32."""
        ...

    @_overload
    def convert_text(value: float | _Fraction, from_: str, to: str) -> float: ...
    @_overload
    def convert_text(value: np.float32, from_: str, to: str) -> np.float32: ...
    @_overload
    def convert_text(value: Measured, from_: str, to: str) -> Measured: ...
    def convert_text(
        value: float | _Fraction | np.float32 | Measured, from_: str, to: str
    ) -> float | np.float32 | Measured:
        """Call the C function rm_unitsglue_convert_text."""
        raise NotImplementedError

    def convert_text_f32(value: float, from_: str, to: str) -> float:
        """Call the C function rm_unitsglue_convert_text_f32."""
        ...

    def arguments(krate: str, function: str, variant: str) -> tuple[Argument, ...]:
        """Call the C function rm_unitsglue_arguments."""
        ...

    def arguments_f32(krate: str, function: str, variant: str) -> tuple[Argument, ...]:
        """Call the C function rm_unitsglue_arguments_f32."""
        ...

    def find_argument(krate: str, function: str, variant: str, name: str) -> Argument:
        """Call the C function rm_unitsglue_find_argument."""
        ...

    def find_argument_f32(krate: str, function: str, variant: str, name: str) -> Argument:
        """Call the C function rm_unitsglue_find_argument_f32."""
        ...

    def check_argument(argument: Argument, unit: Unit) -> Conversion:
        """Call the C function rm_unitsglue_check_argument."""
        ...

    def check_argument_f32(argument: Argument, unit: Unit) -> Conversion:
        """Call the C function rm_unitsglue_check_argument_f32."""
        ...

    @_dataclass(frozen=True, slots=True)
    class TableResult:
        """The result of `convert_table`: values, row errors (None or an exception), counts."""

        values: tuple[float, ...]
        errors: tuple[Exception | None, ...]
        converted: int
        failed: int
        first_failed: int | None

    def convert_table(
        *, values: Sequence[float], from_units: Sequence[str], to_unit: str
    ) -> TableResult:
        """Convert a table of values, each with its own unit text, to one unit (see README)."""
        ...

    def bulk_shape(name: str) -> tuple[int, int, int]:
        """Return the id, the number of inputs and the number of results of a bulk function."""
        ...

    def call_batch(
        function: str | int,
        inputs: object,
        outputs: object,
        status: object,
        **options: object,
    ) -> tuple[object, ...] | None:
        """Run a bulk function on many rows with one call (buffer protocol, no GIL).

        Keywords ask for statistics in the same pass; the call then returns one statistics
        object for each result column.
        """
        ...

    def call_array(
        name: str,
        inputs: object,
        **options: object,
    ) -> tuple[object, ...]:
        """Run a bulk function on lists, NumPy arrays or pandas columns (extra: numpy)."""
        ...
else:
    import importlib
    from functools import wraps

    # The compiled pyo3 module when it is present (the wheel), else the ctypes layer.
    try:
        from . import _native_pyo3 as _backend
    except ImportError:
        from . import _bulk, _errors, _functions, _measured
        from . import _native as _backend
        from ._native import LIB, LibraryNotFoundError

        __version__ = LIB.rm_unitsglue_version().decode()
        _exports = (
            {"LibraryNotFoundError": LibraryNotFoundError} | _errors.EXPORTS | _functions.EXPORTS
        ) | {"bulk_shape": _bulk.bulk_shape, "call_batch": _bulk.call_batch}
        _exports |= {"Measured": _measured.Measured}
        for _name, _measure in (
            ("convert", _measured.convert_measured),
            ("convert_text", _measured.convert_text_measured),
        ):
            _exports[_name] = _measured.accept_measured(_exports[_name], _measure)
    else:
        from importlib import metadata as _metadata

        _hidden = {"ERRORS", "EXPORTS", "raise_sample"}
        _exports = {
            name: getattr(_backend, name)
            for name in dir(_backend)
            if not name.startswith("_") and name not in _hidden
        }
        try:
            __version__ = _metadata.version("pyrmathunitsglue")
        except _metadata.PackageNotFoundError:
            __version__ = "0.1.2"
        from . import _measured_type

        def _lazy(plain: object, name: str) -> object:
            """Take a measured value too; the ctypes layer loads only on that call."""

            @wraps(plain)  # type: ignore[arg-type]
            def call(value: object, from_: object, to: object) -> object:
                if hasattr(value, "nominal") and hasattr(value, "std_dev"):
                    measured = importlib.import_module("._measured", __package__)
                    return getattr(measured, name)(value, from_, to)
                return plain(value, from_, to)  # type: ignore[operator]

            return call

        _exports["Measured"] = _measured_type.Measured
        _exports["convert"] = _lazy(_exports["convert"], "convert_measured")
        _exports["convert_text"] = _lazy(_exports["convert_text"], "convert_text_measured")
    from ._bulk import call_array, with_statistics
    from ._forms import accept_forms
    from ._table import TableResult, convert_table

    for _name in ("convert", "convert_text"):
        _exports[_name] = accept_forms(_exports[_name], _exports[_name + "_f32"], _name)
    _exports["call_batch"] = with_statistics(_exports["call_batch"])
    _exports["call_array"] = call_array
    _exports["convert_table"] = convert_table
    _exports["TableResult"] = TableResult
    globals().update(_exports, __all__=sorted(_exports))
