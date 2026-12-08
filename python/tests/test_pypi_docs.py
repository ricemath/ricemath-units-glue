# Copyright (c) 2026 Kevin J. Rice
"""Check the documents that the PyPI sidebar links: files, links, metadata and examples."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pytest

PACKAGE = Path(__file__).resolve().parents[1]
ROOT = PACKAGE.parent
NAMES = ("python-install.md", "python-wheels.md", "python-notes.md")
BASE = "https://github.com/ricemath/ricemath-units-glue/blob/main/"
BLOCK = re.compile(r"^```python\n(.*?)^```$", re.MULTILINE | re.DOTALL)


def _text(name: str) -> str:
    return (ROOT / "docs" / name).read_text(encoding="utf-8")


@pytest.mark.parametrize("name", NAMES)
def test_document_title_links_and_words(name: str) -> None:
    """Given a document, it has a title, live relative links and no repository-work text."""
    text = _text(name)
    assert text.startswith("# ")
    for link in re.findall(r"\]\(\s*([^)\s]+)", text):
        if not link.startswith(("https://", "#")):
            assert (ROOT / "docs" / link.split("#")[0]).is_file(), link
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert banned not in text, banned


def test_install_guide_facts() -> None:
    """Given the install guide, it has the install, environment, build and library facts."""
    text = _text("python-install.md")
    gate = (ROOT / "tools" / "gate.sh").read_text(encoding="utf-8")
    build = "maturin build --release --offline --locked --out"
    assert build in gate
    for fact in (
        "pip install pyrmathunitsglue",
        "CPython 3.11 or later",
        ". .venv/bin/activate",
        ".venv\\Scripts\\activate",
        build,
        "RICEMATH_UNITS_GLUE_LIB",
        "LibraryNotFoundError",
        "pip uninstall pyrmathunitsglue",
    ):
        assert fact in text, fact


def test_wheel_table_lists_each_workflow_target() -> None:
    """Given wheels.yml, each of its targets has a table row with a platform tag."""
    workflow = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    targets = re.findall(r"^\s+target: ([a-z0-9_]+-\S+)$", workflow, re.MULTILINE)
    text = _text("python-wheels.md")
    rows = [line for line in text.splitlines() if line.startswith("| ")]
    assert targets
    for target in targets:
        (row,) = [line for line in rows if f"`{target}`" in line]
        assert re.search(r"manylinux|macosx|win_amd64", row), row
    assert "pyrmathunitsglue._native_pyo3" in text


def test_pyproject_urls_and_readme_links() -> None:
    """Given the package page, the sidebar and the readme link the documents."""
    project = tomllib.loads((PACKAGE / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    readme = (PACKAGE / "README.md").read_text(encoding="utf-8")
    for key, name in zip(("Install", "Wheels", "Python notes"), NAMES, strict=True):
        assert project["urls"][key] == f"{BASE}docs/{name}"
        assert f"]({BASE}docs/{name})" in readme
    assert (ROOT / "CHANGELOG.md").is_file()
    assert project["urls"]["Changelog"] == f"{BASE}CHANGELOG.md"


@pytest.mark.parametrize("name", ["python-install.md", "python-notes.md"])
def test_python_blocks_run(name: str, tmp_path: Path) -> None:
    """Given a document, each python block runs, except one marked `# not run`."""
    blocks = [b for b in BLOCK.findall(_text(name)) if not b.startswith("# not run\n")]
    assert blocks
    for number, code in enumerate(blocks):
        script = tmp_path / f"block_{number}.py"
        script.write_text(code, encoding="utf-8")
        with contextlib.redirect_stdout(io.StringIO()):
            runpy.run_path(str(script), run_name="__main__")
