# Copyright (c) 2026 Kevin J. Rice
"""Run the Python examples shown on the worked examples page."""

import contextlib
import io
import re
import runpy
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
PAGE = ROOT / "docs" / "pages" / "examples.md"
FENCE = re.compile(r"^```(\w+)\n(.*?)^```$", re.MULTILINE | re.DOTALL)


def test_worked_examples_python_blocks_match_results(tmp_path: Path) -> None:
    """Each example has runnable Python whose output matches its result block."""
    if not (ROOT / "docs").is_dir():
        print("docs/ is absent from this package; worked examples are not bundled")
        return
    assert PAGE.is_file(), f"worked examples page is absent: {PAGE}"
    page = PAGE.read_text(encoding="utf-8")
    sections = re.split(r"(?m)^## (.+)$", page)
    examples = list(zip(sections[1::2], sections[2::2]))
    assert examples, "worked examples page has no examples"

    for number, (heading, body) in enumerate(examples):
        blocks = FENCE.findall(body)
        python_blocks = [code for kind, code in blocks if kind == "python"]
        rust_blocks = [code for kind, code in blocks if kind == "rust"]
        texts = [code for kind, code in blocks if kind == "text"]
        assert not rust_blocks or python_blocks, f"{heading}: Rust example has no Python block"
        assert len(python_blocks) == 1, f"{heading}: expected one Python block"
        assert len(texts) == 1, f"{heading}: expected one result block"

        script = tmp_path / f"worked_example_{number}.py"
        script.write_text(python_blocks[0], encoding="utf-8")
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            runpy.run_path(str(script), run_name="__main__")
        expected = texts[0]
        if not expected.endswith("\n"):
            expected += "\n"
        assert output.getvalue() == expected, f"{heading}: printed result differs from page"
