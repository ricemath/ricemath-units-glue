# Copyright (c) 2026 Kevin J. Rice
"""The installed wheel: it uses the compiled pyo3 module and holds the ctypes layer files.

The gate runs this file in a fresh virtual environment with the wheel installed, from a folder
outside the checkout, with RICEMATH_UNITS_GLUE_WHEEL naming the wheel file.
"""

import inspect
import os
import sys
import zipfile
from pathlib import Path

import pyrmathunitsglue as glue
import pytest

WHEEL_VARIABLE = "RICEMATH_UNITS_GLUE_WHEEL"
CTYPES_FILES = {"__init__.py", "_errors.py", "_functions.py", "_native.py", "py.typed"}


def wheel_names() -> list[str]:
    """Return the file names in the wheel named by the variable, or fail and name it."""
    value = os.environ.get(WHEEL_VARIABLE)
    if not value:
        pytest.fail(f"{WHEEL_VARIABLE} is not set: it names the built wheel file")
    with zipfile.ZipFile(value) as wheel:
        return wheel.namelist()


def test_installed_wheel_uses_pyo3() -> None:
    """Given the installed wheel, when the package is imported, then _native_pyo3 is in use."""
    location = Path(glue.__file__).resolve()
    assert Path(sys.prefix).resolve() in location.parents, location
    backend = sys.modules["pyrmathunitsglue._native_pyo3"]
    assert vars(glue)["_backend"] is backend
    assert Path(backend.__file__).resolve().parent == location.parent
    assert glue.Unit is backend.Unit
    assert inspect.unwrap(glue.convert) is backend.convert
    assert inspect.unwrap(glue.convert_text) is backend.convert_text
    assert glue.UnitsGlueError is backend.UnitsGlueError


def test_wheel_contents() -> None:
    """Given the built wheel, when its file list is read, then it holds pyo3 and ctypes files."""
    names = wheel_names()
    package = {
        n.removeprefix("pyrmathunitsglue/") for n in names if n.startswith("pyrmathunitsglue/")
    }
    assert package >= CTYPES_FILES, sorted(package)
    compiled = [n for n in package if n.startswith("_native_pyo3.") and not n.endswith(".pyi")]
    assert len(compiled) == 1, sorted(package)
    assert compiled[0].endswith((".abi3.so", ".pyd")), compiled
