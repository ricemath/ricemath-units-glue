# Copyright (c) 2026 Kevin J. Rice
"""Check the package page: the README example, its output, its links and its metadata."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")


def test_readme_example_prints_the_stated_output(tmp_path: Path) -> None:
    """The first python block runs and prints the text block that follows it."""
    match = re.search(
        r"^```python\n(.*?)^```$.*?^```text\n(.*?)^```$", README, re.MULTILINE | re.DOTALL
    )
    assert match is not None
    assert README.index("```python") == match.start()
    code, expected = match.groups()
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        runpy.run_path(str(script), run_name="__main__")
    assert expected
    assert output.getvalue() == expected


def test_readme_sections_and_links() -> None:
    """The page has its sections, only https links, and no repository-work text."""
    assert README.startswith("# pyrmathunitsglue\n")
    assert [line for line in README.splitlines() if line.startswith("## ")] == [
        "## Install",
        "## Example",
        "## What you can calculate",
        "## Errors and number types",
        "## Accuracy",
        "## Rust core",
        "## Licence",
    ]
    assert "pip install pyrmathunitsglue" in README
    links = re.findall(r"\]\(\s*([^)\s]+)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    assert links
    assert [link for link in links if not link.startswith("https://")] == []
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        # Case matters: the class name UnknownErrorError holds these letters in another case.
        assert banned not in README


def test_pyproject_readme_and_urls() -> None:
    """PyPI takes the page from README.md and shows the four project links."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text.splitlines()
    project = tomllib.loads(text)["project"]
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])
