# Copyright (c) 2026 Kevin J. Rice
"""Check the package page: the README example, its output, its links and its metadata."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")


def test_readme_example_prints_the_stated_output() -> None:
    """The first python block runs and prints the text block that follows it."""
    match = re.search(r"^```python\n(.*?)^```$.*?^```text\n(.*?)^```$", README, re.M | re.S)
    assert match is not None
    assert README.index("```python") == match.start()
    code, expected = match.groups()
    run = subprocess.run(
        [sys.executable, "-c", code], capture_output=True, text=True, check=True, timeout=30,
    )
    assert expected
    assert run.stdout == expected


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
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.M)
    assert links
    assert [link for link in links if not link.startswith("https://")] == []
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        assert banned not in README.lower()


def test_pyproject_readme_and_urls() -> None:
    """PyPI takes the page from README.md and shows the four project links."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text.splitlines()
    project = tomllib.loads(text)["project"]
    assert len(project["description"]) <= 120
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])
