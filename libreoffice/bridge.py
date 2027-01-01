"""Call the C library of capi/ for Calc (ctypes, standard library only).

A Calc exception shows only a number code. A library failure is a text that starts
with "#", gives the error kind and names the argument, for example
"#INVALID_INPUT: value". The library is loaded once.
"""

from __future__ import annotations

import ctypes
import importlib
import json
import math
import platform
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

_HERE = Path(__file__).absolute().parent
_SYSTEMS = {"linux": "linux", "windows": "windows", "darwin": "macos"}
_MACHINES = {"x86_64": "x86_64", "amd64": "x86_64", "arm64": "arm64", "aarch64": "arm64"}
_FILES = {
    "linux": "libricemath_units_glue_capi.so",
    "windows": "ricemath_units_glue_capi.dll",
    "macos": "libricemath_units_glue_capi.dylib",
}
_I32_MIN = -(2**31)
_I32_MAX = 2**31 - 1
_I128_MIN = -(2**127)
_I128_MAX = 2**127 - 1


class I128(ctypes.Structure):
    """An i128 in two words."""

    _fields_ = [("lo", ctypes.c_uint64), ("hi", ctypes.c_int64)]


class Unit(ctypes.Structure):
    """RmUnitsglueUnit."""

    _fields_ = [
        ("exponents", ctypes.c_int32 * 7),
        ("pi", ctypes.c_int32),
        ("factor_num", I128),
        ("factor_den", I128),
        ("offset_num", I128),
        ("offset_den", I128),
        ("value", ctypes.c_double),
    ]


class Text(ctypes.Structure):
    """RmUnitsglueText."""

    _fields_ = [("ptr", ctypes.c_void_p), ("len", ctypes.c_size_t)]


class Rational(ctypes.Structure):
    """RmUnitsglueRational."""

    _fields_ = [("num", I128), ("den", I128)]


class Conversion(ctypes.Structure):
    """RmUnitsglueConversion."""

    _fields_ = [("ratio", Rational), ("pi", ctypes.c_int32), ("zero", Rational)]


class Prefix(ctypes.Structure):
    """RmUnitsgluePrefix."""

    _fields_ = [("symbol", Text), ("name", Text), ("exponent", ctypes.c_int32)]


class Argument(ctypes.Structure):
    """RmUnitsglueArgument."""

    _fields_ = [
        ("krate", Text),
        ("function", Text),
        ("variant", Text),
        ("name", Text),
        ("stated", Text),
        ("expression", Text),
        ("role", ctypes.c_int32),
        ("unit", Unit),
    ]


class Detail(ctypes.Structure):
    """RmUnitsglueErrorDetail."""

    _fields_ = [
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    ]


class FailureError(Exception):
    """A failure with the kind name and the argument name."""

    def __init__(self, kind: str, argument: str) -> None:
        """Keep the error kind and argument for the cell text."""
        super().__init__(kind, argument)
        self.kind = kind
        self.argument = argument

    def text(self) -> str:
        """Return the cell text."""
        return f"#{self.kind}: {self.argument}" if self.argument else "#" + self.kind


# Keep the original exception name available to bridge callers.
Failure = FailureError

_state: dict = {"lib": None}


def platform_key() -> str:
    """Return the folder name under lib/ for this machine."""
    system = _SYSTEMS.get(platform.system().lower(), platform.system().lower())
    machine = _MACHINES.get(platform.machine().lower(), platform.machine().lower())
    return f"{system}-{machine}"


def library_path() -> str:
    """Return the path of the library file for this platform, inside the extension folder."""
    key = platform_key()
    filename = _FILES.get(key.split("-")[0], "libricemath_units_glue_capi.so")
    return str(_HERE / "lib" / key / filename)


def load(path: str | None = None) -> ctypes.CDLL:
    """Load the library once and return it."""
    if _state["lib"] is None:
        lib = ctypes.CDLL(path or library_path())
        lib.rm_unitsglue_error_kind_name.restype = ctypes.c_char_p
        lib.rm_unitsglue_version.restype = ctypes.c_char_p
        _state["lib"] = lib
    return _state["lib"]


def _i128(n: int, name: str) -> I128:
    if isinstance(n, bool) or not isinstance(n, int) or not _I128_MIN <= n <= _I128_MAX:
        kind = "INVALID_INPUT"
        raise Failure(kind, name)
    return I128(n & (2**64 - 1), n >> 64)


def _int(v: I128) -> int:
    return (v.hi << 64) | v.lo


def _text_of(t: Text) -> str:
    return ctypes.string_at(t.ptr, t.len).decode("utf-8") if t.len else ""


def _bytes(value: object, name: str) -> bytes:
    if not isinstance(value, str):
        kind = "INVALID_INPUT"
        raise Failure(kind, name)
    return value.encode("utf-8")


def _number(value: object, name: str) -> float:
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        kind = "INVALID_INPUT"
        raise Failure(kind, name)
    return float(value)


def _integer(value: object, name: str, low: int = _I32_MIN, high: int = _I32_MAX) -> int:
    n = _number(value, name)
    if not math.isfinite(n) or n != int(n) or not low <= n <= high:
        kind = "INVALID_INPUT"
        raise Failure(kind, name)
    return int(n)


def _cells(value: object, name: str) -> list[object]:
    if isinstance(value, (tuple, list)):
        out = []
        for item in value:
            out.extend(item if isinstance(item, (tuple, list)) else [item])
        return out
    kind = "INVALID_INPUT"
    raise Failure(kind, name)


def _status(code: int, names: list[str]) -> None:
    """Raise Failure for a non-zero code; names are the argument names by position."""
    if code == 0:
        return
    kind = load().rm_unitsglue_error_kind_name(code).decode("ascii").upper()
    position = code >> 8
    argument = names[position - 1] if 0 < position <= len(names) else ""
    raise Failure(kind, argument)


def _run(name: str, names: list[str], *args: object) -> None:
    """Call a C function whose last argument is the detail; return the code through _status."""
    detail = Detail()
    code = getattr(load(), "rm_unitsglue_" + name)(*args, ctypes.byref(detail))
    if code != 0 and detail.field and not (code >> 8):
        raise Failure(
            load().rm_unitsglue_error_kind_name(code).decode("ascii").upper(),
            detail.field.decode("ascii"),
        )
    _status(code, names)


def _unit_in(value: object, name: str) -> Unit:
    """Read a unit from unit text or from a row of 13 cells."""
    if isinstance(value, str):
        return parse_unit_raw(value, name)
    cells = _cells(value, name)
    if len(cells) != 13:
        kind = "INVALID_INPUT"
        raise Failure(kind, name)
    u = Unit()
    for i in range(7):
        u.exponents[i] = _integer(cells[i], name)
    u.pi = _integer(cells[7], name, -4, 4)
    u.factor_num, u.factor_den, u.offset_num, u.offset_den = (
        _i128(_exact(cells[i], name), name) for i in range(8, 12)
    )
    u.value = _number(cells[12], name)
    return u


def _exact(cell: object, name: str) -> int:
    if isinstance(cell, str):
        text = cell.strip()
        if text.lstrip("-").isdigit():
            return int(text)
        kind = "INVALID_INPUT"
        raise Failure(kind, name)
    n = _number(cell, name)
    if n != int(n):
        kind = "INVALID_INPUT"
        raise Failure(kind, name)
    return int(n)


def _unit_row(u: Unit) -> list[object]:
    cells: list[object] = [float(e) for e in u.exponents]
    cells.append(float(u.pi))
    return (
        cells
        + [str(_int(x)) for x in (u.factor_num, u.factor_den, u.offset_num, u.offset_den)]
        + [u.value]
    )


def _rational_row(r: Rational) -> list[str]:
    return [str(_int(r.num)), str(_int(r.den))]


def _conversion_row(c: Conversion) -> list[object]:
    return [*_rational_row(c.ratio), float(c.pi), *_rational_row(c.zero)]


def _argument_row(a: Argument) -> list[object]:
    head = [
        _text_of(getattr(a, f))
        for f in ("krate", "function", "variant", "name", "stated", "expression")
    ]
    return [*head, float(a.role), *_unit_row(a.unit)]


def parse_unit_raw(text: str, name: str = "text") -> Unit:
    """Parse a unit expression into a Unit struct."""
    raw = _bytes(text, name)
    u = Unit()
    _run("parse_unit", [name], ctypes.c_char_p(raw), ctypes.c_size_t(len(raw)), ctypes.byref(u))
    return u


def _two(fn: str, a: object, b: object, names: list[str]) -> tuple[list[object], ...]:
    out = Unit()
    _run(
        fn,
        names,
        ctypes.byref(_unit_in(a, names[0])),
        ctypes.byref(_unit_in(b, names[1])),
        ctypes.byref(out),
    )
    return (_unit_row(out),)


def product(a: object, b: object) -> tuple[list[object], ...]:
    """Multiply two units."""
    return _two("product", a, b, ["a", "b"])


def quotient(a: object, b: object) -> tuple[list[object], ...]:
    """Divide two units."""
    return _two("quotient", a, b, ["a", "b"])


def power(u: object, k: object) -> tuple[list[object], ...]:
    """Raise a unit to an integer power."""
    out = Unit()
    _run(
        "power",
        ["u", "k"],
        ctypes.byref(_unit_in(u, "u")),
        ctypes.c_int32(_integer(k, "k")),
        ctypes.byref(out),
    )
    return (_unit_row(out),)


def root(u: object, n: object) -> tuple[list[object], ...]:
    """Take an exact root of a unit."""
    out = Unit()
    _run(
        "root",
        ["u", "n"],
        ctypes.byref(_unit_in(u, "u")),
        ctypes.c_int32(_integer(n, "n", 1)),
        ctypes.byref(out),
    )
    return (_unit_row(out),)


def factor_value(u: object) -> float:
    """Return the SI factor."""
    out = ctypes.c_double()
    _run("factor_value", ["u"], ctypes.byref(_unit_in(u, "u")), ctypes.byref(out))
    return out.value


def conversion(from_unit: object, to_unit: object) -> tuple[list[object], ...]:
    """Return the exact conversion map."""
    out = Conversion()
    n = ["from", "to"]
    _run(
        "conversion",
        n,
        ctypes.byref(_unit_in(from_unit, n[0])),
        ctypes.byref(_unit_in(to_unit, n[1])),
        ctypes.byref(out),
    )
    return (_conversion_row(out),)


def convert(value: object, from_unit: object, to_unit: object) -> float:
    """Convert a value between units."""
    out = ctypes.c_double()
    n = ["value", "from", "to"]
    v = _number(value, n[0])
    _run(
        "convert",
        n,
        ctypes.c_double(v),
        ctypes.byref(_unit_in(from_unit, n[1])),
        ctypes.byref(_unit_in(to_unit, n[2])),
        ctypes.byref(out),
    )
    return out.value


def convert_exact(value: object, from_unit: object, to_unit: object) -> tuple[list[str], ...]:
    """Convert an exact rational given as "num/den"."""
    n = ["value", "from", "to"]
    parts = value.split("/") if isinstance(value, str) else []
    if len(parts) != 2:
        kind = "INVALID_INPUT"
        raise Failure(kind, n[0])
    r = Rational(_i128(_exact(parts[0], n[0]), n[0]), _i128(_exact(parts[1], n[0]), n[0]))
    out = Rational()
    _run(
        "convert_exact",
        n,
        ctypes.byref(r),
        ctypes.byref(_unit_in(from_unit, n[1])),
        ctypes.byref(_unit_in(to_unit, n[2])),
        ctypes.byref(out),
    )
    return (_rational_row(out),)


def format_base(d: object, buf: int) -> str:
    """Format 7 dimension exponents as SI base units."""
    cells = _cells(d, "d")
    if len(cells) != 7:
        kind = "INVALID_INPUT"
        raise Failure(kind, "d")
    arr = (ctypes.c_int32 * 7)(*[_integer(c, "d") for c in cells])
    size = _integer(buf, "buf", 0, 1 << 20)
    memory = ctypes.create_string_buffer(max(size, 1))
    out = ctypes.c_size_t()
    _run(
        "format_base",
        ["d", "buf"],
        ctypes.byref(arr),
        memory,
        ctypes.c_size_t(size),
        ctypes.byref(out),
    )
    return memory.raw[: out.value].decode("utf-8")


def symbol_of(u: object) -> str:
    """Return the table symbol of a unit."""
    out = Text()
    _run("symbol_of", ["u"], ctypes.byref(_unit_in(u, "u")), ctypes.byref(out))
    return _text_of(out)


def find_unit(symbol: str) -> tuple[list[object], ...]:
    """Look up a unit symbol."""
    raw = _bytes(symbol, "symbol")
    out = Unit()
    _run(
        "find_unit", ["symbol"], ctypes.c_char_p(raw), ctypes.c_size_t(len(raw)), ctypes.byref(out)
    )
    return (_unit_row(out),)


def find_prefix(symbol: str) -> tuple[list[object], ...]:
    """Look up a prefix symbol."""
    raw = _bytes(symbol, "symbol")
    out = Prefix()
    _run(
        "find_prefix",
        ["symbol"],
        ctypes.c_char_p(raw),
        ctypes.c_size_t(len(raw)),
        ctypes.byref(out),
    )
    return ([_text_of(out.symbol), _text_of(out.name), float(out.exponent)],)


def parse_unit(text: str) -> tuple[list[object], ...]:
    """Parse a unit expression."""
    return (_unit_row(parse_unit_raw(text)),)


def convert_text(value: object, from_text: object, to_text: object) -> float:
    """Convert a value between unit expressions."""
    n = ["value", "from", "to"]
    a, b = _bytes(from_text, n[1]), _bytes(to_text, n[2])
    out = ctypes.c_double()
    _run(
        "convert_text",
        n,
        ctypes.c_double(_number(value, n[0])),
        ctypes.c_char_p(a),
        ctypes.c_size_t(len(a)),
        ctypes.c_char_p(b),
        ctypes.c_size_t(len(b)),
        ctypes.byref(out),
    )
    return out.value


def _three(krate: str, function: str, variant: str) -> list[bytes]:
    n = ["krate", "fn", "variant"]
    return [_bytes(krate, n[0]), _bytes(function, n[1]), _bytes(variant, n[2])]


def arguments(krate: str, function: str, variant: str) -> tuple[tuple[str], ...]:
    """Return the argument rows as a column of JSON texts."""
    k, f, v = _three(krate, function, variant)
    cap = 512
    buf = (Argument * cap)()
    count = ctypes.c_size_t()
    _run(
        "arguments",
        ["krate", "fn", "variant"],
        ctypes.c_char_p(k),
        ctypes.c_size_t(len(k)),
        ctypes.c_char_p(f),
        ctypes.c_size_t(len(f)),
        ctypes.c_char_p(v),
        ctypes.c_size_t(len(v)),
        buf,
        ctypes.c_size_t(cap),
        ctypes.byref(count),
    )
    return tuple((json.dumps(_argument_row(buf[i])),) for i in range(count.value))


def find_argument(krate: str, function: str, variant: str, name: str) -> tuple[list[object], ...]:
    """Return one argument row."""
    k, f, v = _three(krate, function, variant)
    nm = _bytes(name, "name")
    out = Argument()
    _run(
        "find_argument",
        ["krate", "fn", "variant", "name"],
        ctypes.c_char_p(k),
        ctypes.c_size_t(len(k)),
        ctypes.c_char_p(f),
        ctypes.c_size_t(len(f)),
        ctypes.c_char_p(v),
        ctypes.c_size_t(len(v)),
        ctypes.c_char_p(nm),
        ctypes.c_size_t(len(nm)),
        ctypes.byref(out),
    )
    return (_argument_row(out),)


def check_argument(argument: object, unit: object) -> tuple[list[object], ...]:
    """Check a unit against a stated argument."""
    cells = _cells(argument, "argument")
    if len(cells) != 20:
        kind = "INVALID_INPUT"
        raise Failure(kind, "argument")
    keep = [_bytes(str(c), "argument") for c in cells[:6]]
    arg = Argument()
    fields = ("krate", "function", "variant", "name", "stated", "expression")
    for i, field in enumerate(fields):
        raw = keep[i]
        setattr(
            arg, field, Text(ctypes.cast(ctypes.c_char_p(raw), ctypes.c_void_p).value, len(raw))
        )
    arg.role = _integer(cells[6], "argument", 0, 1)
    arg.unit = _unit_in(tuple(cells[7:]), "argument")
    out = Conversion()
    _run(
        "check_argument",
        ["argument", "unit"],
        ctypes.byref(arg),
        ctypes.byref(_unit_in(unit, "unit")),
        ctypes.byref(out),
    )
    del keep
    return (_conversion_row(out),)


def _table() -> ModuleType:
    """Return the generated function table, next to this file or in generated/."""
    generated = _HERE / "generated"
    if generated.is_dir() and str(generated) not in sys.path:
        sys.path.append(str(generated))
    return importlib.import_module("unitsglue_table")


def bulk_find(name: object) -> int:
    """Return the native bulk function id, or -1 for an unknown exact name."""
    raw = _bytes(name, "name")
    return load().rm_unitsglue_bulk_find(ctypes.c_char_p(raw), ctypes.c_size_t(len(raw)))


def bulk_shape(function: object) -> int:
    """Return the packed native column counts, or -1 for an unknown unsigned id."""
    identifier = _integer(function, "function", 0, 2**32 - 1)
    return load().rm_unitsglue_bulk_shape(ctypes.c_uint32(identifier))


def call(method: str, *args: object) -> object:
    """Call a function by its method name; Calc gives None for a left out argument.

    Return the value, or the "#..." text of a failure.
    """
    try:
        return _invoke(method, args)
    except Failure as e:
        return e.text()


def _invoke(method: str, args: tuple[object, ...]) -> object:
    fn = _DISPATCH.get(method)
    if fn is None:
        kind = "UNKNOWN_FUNCTION"
        raise Failure(kind, method)
    if any(a is None for a in args):
        names = [p[1] for f in _table().FUNCTIONS if f[1] == method for p in f[3]]
        kind = "INVALID_INPUT"
        raise Failure(kind, names[[a is None for a in args].index(True)])
    return fn(*args)


_DISPATCH = {
    "bulkFind": bulk_find,
    "bulkShape": bulk_shape,
    "product": product,
    "quotient": quotient,
    "power": power,
    "root": root,
    "factorValue": factor_value,
    "conversion": conversion,
    "convert": convert,
    "convertExact": convert_exact,
    "formatBase": format_base,
    "symbolOf": symbol_of,
    "findUnit": find_unit,
    "findPrefix": find_prefix,
    "parseUnit": parse_unit,
    "convertText": convert_text,
    "arguments": arguments,
    "findArgument": find_argument,
    "checkArgument": check_argument,
}

if __name__ == "__main__":
    sys.stdout.write(load().rm_unitsglue_version().decode() + "\n")
