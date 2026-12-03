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
from dataclasses import astuple, is_dataclass
from pathlib import Path

import pytest
import ricemath_units_glue as glue
from ricemath_units_glue import _errors as errors
from ricemath_units_glue import _native as native

_NAMES = [row[0] for row in native.PROTOTYPES[:16:2]]
_ROWS = [
    line.split("\t")
    for line in Path(os.environ["RICEMATH_UNITS_GLUE_RESULTS"]).read_text().splitlines()
    if line.startswith("R\t") and int(line.split("\t")[2]) < len(_NAMES)
]


def _read(data: list, codec: str) -> object:
    if codec == "b":
        limbs, data[:4] = data[:4], []
        number = sum(int(v) << (32 * i) for i, v in enumerate(limbs))
        return number - (1 << 128) if number >> 127 else number
    if codec in "vn":
        return data.pop(0) if codec == "v" else int(data.pop(0))
    if codec == "u":
        return glue.Unit(
            tuple(_read(data, "n") for _ in range(7)),
            _read(data, "n"),
            *(_read(data, "b") for _ in range(4)),
            _read(data, "v"),
        )
    if codec == "r":
        return glue.Rational(_read(data, "b"), _read(data, "b"))
    return glue.Conversion(_read(data, "r"), _read(data, "n"), _read(data, "r"))


def _bits(value: object, precision: str) -> object:
    if isinstance(value, float):
        return struct.pack("<f" if precision == "f32" else "<d", value)
    if is_dataclass(value):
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
    nodes = {
        node.name: node for node in tree.body if isinstance(node, (ast.ClassDef, ast.FunctionDef))
    }
    for name in glue.__all__:
        node = nodes[name]
        if isinstance(node, ast.FunctionDef) and list(
            inspect.signature(getattr(glue, name)).parameters,
        ) != [arg.arg for arg in node.args.args]:
            pytest.fail(name)
    version = Path("Cargo.toml").read_text().split('version = "', 1)[1].split('"', 1)[0]
    if glue.__version__ != version:
        pytest.fail(glue.__version__)

    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_units_glue"],
        check=False,
        capture_output=True,
        text=True,
        env={**os.environ, "RICEMATH_UNITS_GLUE_LIB": "/absent/units-glue.so"},
    )
    if not result.returncode or "LibraryNotFoundError" not in result.stderr:
        pytest.fail(result.stderr)


@pytest.mark.parametrize("operation", ["root", "convert"])
def test_error_details(operation: str) -> None:
    """Given invalid inputs, when called, then class, reason and details match C."""
    kind = native.PROTOTYPES[0][1][0]._type_
    unit = kind()
    out, detail = ct.c_double(), native.Detail()
    function = getattr(native.LIB, "rm_unitsglue_" + operation)
    args = (unit, 0) if operation == "root" else (float("nan"), unit, unit)
    code = function(*args, ct.byref(kind() if operation == "root" else out), ct.byref(detail))
    with pytest.raises(errors.ERRORS[code & 255]) as caught:
        getattr(glue, operation)(
            *(glue.Unit((0,) * 7, 0, 0, 0, 0, 0, 0.0) if v is unit else v for v in args),
        )
    if caught.value.reason != detail.reason.decode() or caught.value.kind_name != "invalid_input":
        pytest.fail(str(caught.value))
