# Copyright (c) 2026 Kevin J. Rice
"""Check the package page: sections, examples and output, links and metadata."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
FENCE = re.compile(r"^```(\w+)\n(.*?)^```$", re.MULTILINE | re.DOTALL)
FUNCTIONS = [
    "product",
    "quotient",
    "power",
    "root",
    "find_unit",
    "find_prefix",
    "parse_unit",
    "convert",
    "convert_exact",
    "convert_text",
    "factor_value",
    "conversion",
    "format_base",
    "symbol_of",
    "arguments",
    "find_argument",
    "check_argument",
]
SECTION_FIELDS = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")


def test_readme_examples_print_the_stated_output(tmp_path: Path) -> None:
    """Every python block runs, and it prints the text block that follows it."""
    blocks = FENCE.findall(README)
    pairs = []
    for i, (kind, code) in enumerate(blocks):
        if kind == "python" and i + 1 < len(blocks) and blocks[i + 1][0] == "text":
            pairs.append((code, blocks[i + 1]))
        elif kind == "python":
            # The import line of the install section is the only block with no output block.
            assert code == "import pyrmathunitsglue as glue\n"
    assert len(pairs) >= 2 + len(FUNCTIONS) + 1
    for number, (code, (kind, expected)) in enumerate(pairs):
        assert kind == "text"
        assert expected
        script = tmp_path / f"readme_example_{number}.py"
        script.write_text(code, encoding="utf-8")
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            runpy.run_path(str(script), run_name="__main__")
        assert output.getvalue() == expected, code


def test_readme_sections_and_links() -> None:
    """The page has its sections in order, absolute links, and no repository-work text."""
    assert README.startswith("# pyrmathunitsglue\n")
    assert [line for line in README.splitlines() if line.startswith("## ")] == [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Bulk calls",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Release notes",
        "## Help",
    ]
    assert "pip install pyrmathunitsglue" in README
    assert README.rstrip().endswith("<!-- user-page -->")
    links = re.findall(r"\]\(\s*([^)\s]+)", README)
    assert links
    base = "https://github.com/ricemath/ricemath-units-glue/"
    for link in links:
        assert link.startswith(("#", base, "https://justanyone.com")), link
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        # Case matters: the class name UnknownErrorError holds these letters in another case.
        assert banned not in README


def test_each_function_has_a_full_section() -> None:
    """Each public function has its own section with every field of the form."""
    for name in FUNCTIONS:
        match = re.search(rf"^### `{name}`\n(.*?)(?=^### |^## )", README, re.MULTILINE | re.DOTALL)
        assert match is not None, name
        body = match.group(1)
        for field in SECTION_FIELDS:
            assert f"- **{field}:**" in body, (name, field)
        assert f"`{name}_f32`" in body
        assert f"(#{name})" in README


def test_pyproject_readme_and_urls() -> None:
    """PyPI takes the page from README.md and shows the project links."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    assert 'readme = "README.md"' in text.splitlines()
    project = tomllib.loads(text)["project"]
    assert len(project["description"]) <= 120
    assert project["keywords"]
    assert {"Homepage", "Documentation", "Repository", "Issues", "Changelog"} <= set(
        project["urls"]
    )
    assert not [c for c in project["classifiers"] if c.startswith("License ::")]
