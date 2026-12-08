# Copyright (c) 2026 Kevin J. Rice
"""The pyo3 functions equal the ctypes functions: names, signatures, results and errors."""

import ast
import dataclasses
import inspect
import re
import struct
from array import array
from pathlib import Path
from types import SimpleNamespace

import pytest
from pyrmathunitsglue import _errors, _functions
from pyrmathunitsglue import _native_pyo3 as native
from pyrmathunitsglue._native import LibraryNotFoundError

ROOT = Path(__file__).resolve().parents[3]
STUBS = ROOT / "python" / "pyrmathunitsglue" / "_native_pyo3.pyi"
TABLE = ROOT / "src" / "generated" / "signatures.rs"
FUNCTIONS = sorted(n for n, v in _functions.EXPORTS.items() if not isinstance(v, type))
# The ctypes layer itself: the package now exports the pyo3 module when it is present.
_CT_EXPORTS = {"LibraryNotFoundError": LibraryNotFoundError} | _errors.EXPORTS | _functions.EXPORTS
ct_layer = SimpleNamespace(**_CT_EXPORTS, __all__=sorted(_CT_EXPORTS))
ROW = re.compile(r'krate: "([^"]*)", function: "([^"]*)", variant: "([^"]*)", .*?name: "([^"]*)"')


def plain(value: object) -> object:
    """Return the class name and fields of a record, recursively; floats as their bits."""
    if dataclasses.is_dataclass(value):
        fields = tuple(plain(getattr(value, f.name)) for f in dataclasses.fields(value))
        return (type(value).__name__, fields)
    if isinstance(value, tuple):
        return tuple(plain(v) for v in value)
    if isinstance(value, float):
        return struct.pack("<d", value)
    return value


def outcome(function: object, *args: object) -> object:
    """Return the plain result, or the class name, message and fields of the error."""
    try:
        return ("ok", plain(function(*args)))
    except (ValueError, TypeError, ArithmeticError, LookupError, AttributeError) as error:
        fields = {k: int(v) if k == "kind" else v for k, v in vars(error).items()}
        return ("error", type(error).__name__, str(error), fields)


def both(name: str, *args: object) -> tuple[object, object]:
    """Return the outcome of the ctypes form and of the pyo3 form."""
    return outcome(getattr(ct_layer, name), *args), outcome(getattr(native, name), *args)


def rows() -> list[tuple[str, str, str, str]]:
    """Rows of the generated signature table (read, not typed)."""
    return ROW.findall(TABLE.read_text(encoding="utf-8"))


def calls() -> list[tuple[str, tuple[object, ...]]]:
    """Good and bad inputs of every function (f64 form name)."""
    unit = ct_layer.find_unit
    m, s, km, hot = unit("m"), unit("s"), unit("km"), unit("degC")
    half = ct_layer.Rational(3, 2)
    row = rows()[0]
    arg = ct_layer.find_argument(*row)
    return [
        ("product", (m, s)),
        ("product", (hot, m)),
        ("product", (m, hot)),
        ("quotient", (m, s)),
        ("quotient", (hot, s)),
        ("power", (m, 3)),
        ("power", (hot, 3)),
        ("root", (ct_layer.power(m, 2), 2)),
        ("root", (m, 2)),
        ("root", (hot, 2)),
        ("factor_value", (km,)),
        ("factor_value", (hot,)),
        ("conversion", (km, m)),
        ("conversion", (m, s)),
        ("convert", (2.5, km, m)),
        ("convert", (2.5, m, s)),
        ("convert_exact", (half, km, m)),
        ("convert_exact", (half, m, s)),
        ("convert_exact", (ct_layer.Rational(1, 0), m, m)),
        ("symbol_of", (m,)),
        ("symbol_of", (km,)),
        ("find_unit", ("km",)),
        ("find_unit", ("zzz",)),
        ("find_unit", ("",)),
        ("find_prefix", ("k",)),
        ("find_prefix", ("zz",)),
        ("parse_unit", ("m/s",)),
        ("parse_unit", ("m/",)),
        ("parse_unit", ("",)),
        ("convert_text", (2.5, "km", "m")),
        ("convert_text", (2.5, "m/", "m")),
        ("convert_text", (2.5, "m", "s")),
        ("arguments", row[:3]),
        ("arguments", ("zz", *row[1:3])),
        ("find_argument", row),
        ("find_argument", ("zz", *row[1:])),
        ("check_argument", (arg, arg.unit)),
        ("check_argument", (arg, hot)),
        ("check_argument", (arg, s)),
    ]


def test_every_public_name_exists() -> None:
    """Given both layers, each public name of the ctypes layer exists in the pyo3 module."""
    missing = [n for n in ct_layer.__all__ if not hasattr(native, n)]
    assert missing == []
    assert len(FUNCTIONS) == 34


@pytest.mark.parametrize("name", FUNCTIONS)
def test_signatures_are_equal(name: str) -> None:
    """Given a function, the parameter names, kinds and defaults are equal."""
    ours, theirs = (
        inspect.signature(getattr(native, name)),
        inspect.signature(getattr(ct_layer, name)),
    )
    assert [(p.name, p.kind, p.default) for p in ours.parameters.values()] == [
        (p.name, p.kind, p.default) for p in theirs.parameters.values()
    ]


@pytest.mark.parametrize(("name", "args"), calls())
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_same_results_and_errors(name: str, args: tuple[object, ...], suffix: str) -> None:
    """Given an input, both forms of both layers give the same result or the same error."""
    ctypes_out, pyo3_out = both(name + suffix, *args)
    assert pyo3_out == ctypes_out


def test_f64_and_f32_forms_exist() -> None:
    """Given each f64 form, the f32 form exists and its floats are float32 values."""
    for name in FUNCTIONS:
        assert callable(getattr(native, name.removesuffix("_f32")))
        assert callable(getattr(native, name.removesuffix("_f32") + "_f32"))
    third = native.convert_f32(1.0, native.find_unit("m"), native.find_unit("ft"))
    assert struct.unpack("f", struct.pack("f", third))[0] == third
    assert native.convert(1.0, native.find_unit("m"), native.find_unit("ft")) != third
    value = native.find_unit_f32("ft").value
    assert struct.unpack("f", struct.pack("f", value))[0] == value
    assert native.find_unit("ft").value != value


def format_calls() -> list[tuple[object, object]]:
    """Slice inputs of `format_base`: buffers, lists, wrong item types, empty and length 1."""
    newton = [1, 1, -2, 0, 0, 0, 0]
    return [
        (tuple(newton), bytearray(32)),
        (newton, bytearray(32)),
        (array("i", newton), bytearray(32)),
        (memoryview(bytes([0, 1, 0, 0, 0, 0, 0])), bytearray(32)),
        (newton, memoryview(bytearray(32))),
        (newton, array("B", bytes(32))),
        (newton, array("I", bytes(32))),
        (array("d", [1.0] * 7), bytearray(32)),
        (newton, bytes(32)),
        (newton, [0] * 32),
        ([0] * 8, bytearray(32)),
        ((), bytearray(32)),
        ((2,), bytearray(32)),
        (newton, bytearray()),
        (newton, bytearray(1)),
        ((), bytearray()),
        ((1,), bytearray(1)),
    ]


@pytest.mark.parametrize(("d", "buf"), format_calls())
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_buffer_protocol_inputs(d: object, buf: object, suffix: str) -> None:
    """Given slice inputs, the result, the written buffer and the error class are equal."""
    name = "format_base" + suffix

    def copy(value: object) -> object:
        if isinstance(value, memoryview) and not value.readonly:
            return memoryview(bytearray(value.tobytes()))
        return type(value)(value) if isinstance(value, (bytearray, list)) else value

    first, second = copy(buf), copy(buf)
    if isinstance(buf, array):
        first, second = array(buf.typecode, buf), array(buf.typecode, buf)
    ctypes_out = outcome(getattr(ct_layer, name), d, first)
    pyo3_out = outcome(getattr(native, name), d, second)
    if ctypes_out[0] == "error" and ctypes_out[1] not in dir(ct_layer):
        assert pyo3_out[:2] == ctypes_out[:2]
    else:
        assert pyo3_out == ctypes_out
    if isinstance(first, (bytearray, memoryview, array)):
        assert bytes(first) == bytes(second)


def test_stubs_match() -> None:
    """Given the stubs, every public name has a stub with the same parameter names."""
    tree = ast.parse(STUBS.read_text(encoding="utf-8"))
    stubbed = {n.name: n for n in tree.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))}
    for name in ct_layer.__all__:
        assert name in stubbed, name
    for name in [*FUNCTIONS, "raise_sample"]:
        stub = stubbed[name]
        assert isinstance(stub, ast.FunctionDef)
        params = inspect.signature(getattr(native, name)).parameters.values()
        assert [a.arg for a in stub.args.args] == [p.name for p in params]
        defaults = [p.default for p in params if p.default is not inspect.Parameter.empty]
        assert [ast.literal_eval(v) for v in stub.args.defaults] == defaults
