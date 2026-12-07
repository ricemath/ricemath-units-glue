# Copyright (c) 2026 Kevin J. Rice
"""Type stubs of the pyo3 module `pyrmunitsglue._native_pyo3`."""

from collections.abc import Buffer, Sequence
from enum import IntEnum

class ErrorKind(IntEnum):
    """The error kinds, in status order from 0."""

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
    """A failure, with the parameter position and only the marked numeric details."""

    status: int
    kind: ErrorKind | int
    kind_name: str
    name: str
    reason: str
    position: int | None

class LibraryNotFoundError(OSError):
    """The selected C library could not be loaded."""

class InvalidInputError(UnitsGlueError, ValueError):
    """Error InvalidInputError of the module."""

class UnitSyntaxError(UnitsGlueError, ValueError):
    """Error UnitSyntaxError of the module."""

class UnknownUnitError(UnitsGlueError, ValueError):
    """Error UnknownUnitError of the module."""

class PrefixNotAllowedError(UnitsGlueError, ValueError):
    """Error PrefixNotAllowedError of the module."""

class AffineInCompoundError(UnitsGlueError, ValueError):
    """Error AffineInCompoundError of the module."""

class DimensionMismatchError(UnitsGlueError, ValueError):
    """Error DimensionMismatchError of the module."""

class NullPointerError(UnitsGlueError, ValueError):
    """Error NullPointerError of the module."""

class PanicError(UnitsGlueError, ValueError):
    """Error PanicError of the module."""

class UnknownErrorError(UnitsGlueError, ValueError):
    """Error UnknownErrorError of the module."""

class NoValueError(UnitsGlueError, ArithmeticError):
    """Error NoValueError of the module."""

class Rational:
    """Record Rational of the library."""

    num: int
    den: int

    def __init__(self, num: int, den: int) -> None: ...

class Conversion:
    """Record Conversion of the library."""

    ratio: Rational
    pi: int
    zero: Rational

    def __init__(self, ratio: Rational, pi: int, zero: Rational) -> None: ...

class Unit:
    """Record Unit of the library."""

    exponents: tuple[int, ...]
    pi: int
    factor_num: int
    factor_den: int
    offset_num: int
    offset_den: int
    value: float

    def __init__(self, exponents: tuple[int, ...], pi: int, factor_num: int, factor_den: int, offset_num: int, offset_den: int, value: float) -> None: ...

class Prefix:
    """Record Prefix of the library."""

    symbol: str
    name: str
    exponent: int

    def __init__(self, symbol: str, name: str, exponent: int) -> None: ...

class Argument:
    """Record Argument of the library."""

    krate: str
    function: str
    variant: str
    name: str
    stated: str
    expression: str
    role: int
    unit: Unit

    def __init__(self, krate: str, function: str, variant: str, name: str, stated: str, expression: str, role: int, unit: Unit) -> None: ...

ERRORS: dict[int, type[UnitsGlueError]]
EXPORTS: dict[str, type]

def raise_sample(kind: int, position: int | None = None, index: int = 0) -> None: ...
def product(a: Unit, b: Unit) -> Unit: ...
def product_f32(a: Unit, b: Unit) -> Unit: ...
def quotient(a: Unit, b: Unit) -> Unit: ...
def quotient_f32(a: Unit, b: Unit) -> Unit: ...
def power(u: Unit, k: int) -> Unit: ...
def power_f32(u: Unit, k: int) -> Unit: ...
def root(u: Unit, n: int) -> Unit: ...
def root_f32(u: Unit, n: int) -> Unit: ...
def factor_value(u: Unit) -> float: ...
def factor_value_f32(u: Unit) -> float: ...
def conversion(from_: Unit, to: Unit) -> Conversion: ...
def conversion_f32(from_: Unit, to: Unit) -> Conversion: ...
def convert(value: float, from_: Unit, to: Unit) -> float: ...
def convert_f32(value: float, from_: Unit, to: Unit) -> float: ...
def convert_exact(value: Rational, from_: Unit, to: Unit) -> Rational: ...
def convert_exact_f32(value: Rational, from_: Unit, to: Unit) -> Rational: ...
def format_base(d: Sequence[int] | Buffer, buf: Buffer) -> str: ...
def format_base_f32(d: Sequence[int] | Buffer, buf: Buffer) -> str: ...
def symbol_of(u: Unit) -> str: ...
def symbol_of_f32(u: Unit) -> str: ...
def find_unit(symbol: str) -> Unit: ...
def find_unit_f32(symbol: str) -> Unit: ...
def find_prefix(symbol: str) -> Prefix: ...
def find_prefix_f32(symbol: str) -> Prefix: ...
def parse_unit(text: str) -> Unit: ...
def parse_unit_f32(text: str) -> Unit: ...
def convert_text(value: float, from_: str, to: str) -> float: ...
def convert_text_f32(value: float, from_: str, to: str) -> float: ...
def arguments(krate: str, function: str, variant: str) -> tuple[Argument, ...]: ...
def arguments_f32(krate: str, function: str, variant: str) -> tuple[Argument, ...]: ...
def find_argument(krate: str, function: str, variant: str, name: str) -> Argument: ...
def find_argument_f32(krate: str, function: str, variant: str, name: str) -> Argument: ...
def check_argument(argument: Argument, unit: Unit) -> Conversion: ...
def check_argument_f32(argument: Argument, unit: Unit) -> Conversion: ...
