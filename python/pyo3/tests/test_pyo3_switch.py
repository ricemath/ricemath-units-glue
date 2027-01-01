# Copyright (c) 2026 Kevin J. Rice
"""The package switch (pyo3 module first, ctypes fallback), the wheels workflow and the docs."""

import importlib
import inspect
import struct
import sys
from pathlib import Path

import pyrmathunitsglue as glue
from pyrmathunitsglue import _native_pyo3 as native

ROOT = Path(__file__).resolve().parents[3]
WORKFLOW = ROOT / ".github" / "workflows" / "wheels.yml"
PLATFORMS = ("linux-x86_64", "linux-aarch64", "macos-x86_64", "macos-arm64", "windows-x64")


def fallback() -> tuple[str, dict[str, object]]:
    """Return the backend name and the public names of the package without the pyo3 module."""
    saved = {n: m for n, m in sys.modules.items() if n.split(".")[0] == "pyrmathunitsglue"}
    for name in saved:
        del sys.modules[name]
    sys.modules["pyrmathunitsglue._native_pyo3"] = None  # type: ignore[assignment]
    try:
        package = importlib.import_module("pyrmathunitsglue")
        names: dict[str, object] = {}
        for name in package.__all__:
            value = getattr(package, name)
            if isinstance(value, type):
                names[name] = sorted(b.__name__ for b in value.__mro__)
            else:
                names[name] = str(inspect.signature(value))
        return vars(package)["_backend"].__name__, names
    finally:
        for name in [n for n in sys.modules if n.split(".")[0] == "pyrmathunitsglue"]:
            del sys.modules[name]
        sys.modules.update(saved)


def test_package_uses_pyo3_when_present() -> None:
    """Given pyo3, when float calls pass through the adapters, then pyo3 supplies their bits."""
    assert vars(glue)["_backend"] is native
    assert inspect.unwrap(glue.convert) is native.convert
    assert inspect.unwrap(glue.convert_text) is native.convert_text
    assert glue.Unit is native.Unit
    from_unit, to_unit = glue.parse_unit("m"), glue.parse_unit("km")
    native_from, native_to = native.parse_unit("m"), native.parse_unit("km")
    for value in (0.0, -459.67, 98.6):
        assert struct.pack("!d", glue.convert(value, from_unit, to_unit)) == struct.pack(
            "!d", native.convert(value, native_from, native_to)
        )
        assert struct.pack("!d", glue.convert_text(value, "m", "km")) == struct.pack(
            "!d", native.convert_text(value, "m", "km")
        )


def test_fallback_to_ctypes_has_the_same_names_signatures_and_errors() -> None:
    """Given no pyo3 module, when the package is imported, then ctypes gives the same names."""
    backend, names = fallback()
    assert backend == "pyrmathunitsglue._native"
    assert sorted(names) == sorted(glue.__all__)
    for name, value in names.items():
        current = getattr(glue, name)
        if isinstance(current, type):
            assert value == sorted(b.__name__ for b in current.__mro__), name
        else:
            assert value == str(inspect.signature(current)), name


def test_workflow_builds_with_maturin_without_publish() -> None:
    """Given wheels.yml, it builds with maturin and uses trusted PyPI publishing."""
    text = WORKFLOW.read_text(encoding="utf-8")
    assert "maturin build" in text
    assert "PyO3/maturin-action@" not in text
    assert "cibuildwheel" not in text
    for platform in PLATFORMS:
        assert f"name: {platform}," in text, platform
    lowered = text.lower()
    for word in ("secrets.", "twine", "upload-pypi", "pypi-token"):
        assert word not in lowered, word
    assert text.count("id-token: write") == 1


def test_docs_describe_pyo3() -> None:
    """Given docs/python.md, it says the wheel uses the compiled module and notes call overhead."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    assert "pyrmathunitsglue._native_pyo3" in text
    assert "the wheel uses the compiled module" in text.lower()
    assert "call overhead" in text.lower()


def test_gate_wheel_step_is_never_skipped() -> None:
    """Given tools/gate.sh, the wheel step builds with maturin and has no SKIPPED branch."""
    gate = (ROOT / "tools" / "gate.sh").read_text(encoding="utf-8")
    start = gate.index('step "Python: wheel build (maturin, pyo3), install and replay"')
    end = gate.index("\nstep ", start + 1)
    step = gate[start:end]
    assert "maturin build" in step
    assert "SKIPPED" not in step
    assert "python/tests/test_replay.py" in step
    assert "python/pyo3/tests/wheel" in step
