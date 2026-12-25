# Copyright (c) 2026 Kevin J. Rice
"""The pyo3 package: outside the root workspace, no unsafe, no numpy crate, a gate step."""

import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
PACKAGE = ROOT / "python" / "pyo3"


def test_workspace_excludes_the_pyo3_package() -> None:
    """Given the root Cargo.toml, python/pyo3 is excluded and is not a workspace member."""
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
    assert workspace["exclude"] == ["python/pyo3"]
    assert workspace["members"] == ["capi", "wasm"]
    members = [ROOT / m / "Cargo.toml" for m in workspace["members"]]
    names = {tomllib.loads(m.read_text(encoding="utf-8"))["package"]["name"] for m in members}
    assert "pyrmathunitsglue-pyo3" not in names


def test_package_is_a_pinned_abi3_cdylib_with_the_root_lints() -> None:
    """Given python/pyo3/Cargo.toml, it is a cdylib with pinned pyo3 and the root lint tables."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    pyo3 = manifest["dependencies"]["pyo3"]
    assert pyo3["version"].startswith("=")
    assert set(pyo3["features"]) == {"extension-module"}
    assert manifest["features"]["default"] == ["abi3"]
    assert manifest["features"]["abi3"] == ["pyo3/abi3-py311"]
    assert manifest["features"]["free-threaded"] == []
    assert manifest["dependencies"]["ricemath-units-glue"] == {"path": "../.."}
    assert manifest["lints"] == {"workspace": True}
    assert manifest["workspace"]["lints"] == root["workspace"]["lints"]
    assert (PACKAGE / "Cargo.lock").is_file()


def test_no_unsafe_and_no_numpy_crate() -> None:
    """Given the package source, it has no unsafe code and no numpy crate dependency."""
    for source in sorted((PACKAGE / "src").rglob("*.rs")):
        text = source.read_text(encoding="utf-8")
        assert "#![forbid(unsafe_code)]" in text or source.name != "lib.rs"
        lines = [
            line
            for line in text.splitlines()
            if "unsafe" in line and "forbid(unsafe_code)" not in line
        ]
        assert lines == [], source
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text(encoding="utf-8"))
    assert "numpy" not in manifest["dependencies"]
    lock = tomllib.loads((PACKAGE / "Cargo.lock").read_text(encoding="utf-8"))
    assert all(p["name"] != "numpy" for p in lock["package"])


def test_gate_has_the_pyo3_step() -> None:
    """Given tools/gate.sh, the pyo3 step builds the package and the earlier Python steps stay."""
    gate = (ROOT / "tools" / "gate.sh").read_text(encoding="utf-8")
    pyo3 = gate.index('step "Python pyo3:')
    assert gate.index('step "Python: package tests under pytest') < pyo3
    assert pyo3 < gate.index('step "Python: wheel build (maturin, pyo3), install and replay"')
    assert "--manifest-path python/pyo3/Cargo.toml" in gate[pyo3:]
    assert gate.rstrip().endswith("printf '\\nGATE GREEN\\n'")
