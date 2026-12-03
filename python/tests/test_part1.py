#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given native Rust hex results, verify the Python ABI, errors and public stubs."""

import ast
import ctypes as ct
import inspect
import os
import struct
import subprocess
import sys
from collections import Counter
from dataclasses import astuple, is_dataclass
from pathlib import Path
from typing import TYPE_CHECKING, cast

import pytest
import ricemath_units_glue as glue
from ricemath_units_glue import _errors as errors
from ricemath_units_glue import _native as native
from ricemath_units_glue._functions import _encode as encode

if TYPE_CHECKING:
    from collections.abc import Callable

_NAMES = [row[0] for row in native.PROTOTYPES[:16:2]]
_ROWS = [
    line.split("\t")
    for line in Path(os.environ["RICEMATH_UNITS_GLUE_RESULTS"]).read_text().splitlines()
    if line.startswith("R\t") and int(line.split("\t")[2]) < len(_NAMES)
]

_VALID_CASES = 2
_seen = Counter()
for _row in _ROWS.copy():
    if _row[1] == "exact" and (_row[6] != "0" or _seen[_row[2]] < _VALID_CASES):
        _ROWS.append([_row[0], "f32", *_row[2:]])
        _seen[_row[2]] += _row[6] == "0"


def _read(data: list, codec: str) -> object:
    if codec == "b":
        limbs, data[:4] = data[:4], []
        number = sum(int(v) << (32 * i) for i, v in enumerate(limbs))
        return number - (1 << 128) if number >> 127 else number
    if codec in "vn":
        return data.pop(0) if codec == "v" else int(data.pop(0))
    constructor, fields = {
        "u": (glue.Unit, "nbbbbv"),
        "r": (glue.Rational, "bb"),
        "c": (glue.Conversion, "rnr"),
    }[codec]
    prefix = [tuple(int(data.pop(0)) for _ in range(7))] if codec == "u" else []
    return cast("Callable[..., object]", constructor)(*prefix, *(_read(data, c) for c in fields))


def _bits(value: object, precision: str) -> object:
    if isinstance(value, float):
        return struct.pack("<f" if precision == "f32" else "<d", value)
    if is_dataclass(value) and not isinstance(value, type):
        value = astuple(value)
    return tuple(_bits(v, precision) for v in value) if isinstance(value, tuple) else value


@pytest.mark.parametrize("row", _ROWS)
def test_rust_bits(row: list[str]) -> None:
    """Given one Rust run, when each twin runs, then its bits or error details agree."""
    _, precision, number, _, inputs, outputs, status, field = row
    index, code = int(number), int(status)

    # Hex f64 bit patterns come from one Rust core run; f32 is packed with struct.pack('<f', v).
    def unpack(text: str) -> list[float]:
        return [struct.unpack("<d", bytes.fromhex(h)[::-1])[0] for h in text.split(",")]

    data = unpack(inputs)
    args = [_read(data, c) for c in ("uu", "uu", "un", "un", "u", "uu", "vuu", "ruu")[index]]
    function = getattr(glue, _NAMES[index] + ("_f32" if precision == "f32" else ""))
    if code:
        with pytest.raises(glue.UnitsGlueError) as caught:
            function(*args)
        error = caught.value
        raw = getattr(native.LIB, "rm_unitsglue_" + function.__name__)
        out, detail = raw.argtypes[-2]._type_(), native.Detail()
        values = [
            encode(v, t._type_) if hasattr(t, "contents") else v
            for v, t in zip(args, raw.argtypes[:-2], strict=True)
        ]
        raw(*values, ct.byref(out), ct.byref(detail))
        if type(error) is not errors.ERRORS[code & 255] or error.reason != detail.reason.decode():
            pytest.fail(str(error))
        actual = error.status, error.name, error.position
        expected = code, "" if field == "-" else field, (code >> 8) - 1 if code >> 8 else None
    else:
        actual = _bits(function(*args), precision)
        expected = _bits(_read(unpack(outputs), "uuuuvcvr"[index]), precision)
    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


def test_exports() -> None:
    """Given the package, when inspected, then exports and signatures match the stub."""
    tree = ast.parse(Path(glue.__file__).with_suffix(".pyi").read_text())
    nodes = {getattr(n, "name", getattr(n, "asname", None)): n for n in ast.walk(tree)}
    for name in glue.__all__:
        node, symbol = nodes[name], getattr(glue, name)
        if isinstance(node, ast.FunctionDef) and (
            not symbol.__doc__
            or symbol.__signature__ != inspect.signature(symbol)
            or not symbol.__annotations__
        ):
            pytest.fail(name)
        if name in ("Unit", "Conversion", "Rational") and symbol.__module__ != glue.__name__:
            pytest.fail(name)
        if isinstance(node, ast.FunctionDef) and list(
            inspect.signature(getattr(glue, name)).parameters,
        ) != [arg.arg for arg in node.args.args]:
            pytest.fail(name)
    for name, args, result_type in native.PROTOTYPES:
        function = getattr(native.LIB, "rm_unitsglue_" + name)
        if function.restype is not result_type or function.argtypes != args:
            pytest.fail(name)
    version = Path("Cargo.toml").read_text().split('version = "', 1)[1].split('"', 1)[0]
    if glue.__version__ != version:
        pytest.fail(glue.__version__)

    env = os.environ | {"RICEMATH_UNITS_GLUE_LIB": "/absent/units-glue.so"}
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_units_glue"],
        check=False,
        capture_output=True,
        text=True,
        env=env,
    )
    if not result.returncode or "LibraryNotFoundError" not in result.stderr:
        pytest.fail(result.stderr)
