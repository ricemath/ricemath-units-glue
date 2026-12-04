# Copyright (c) 2026 Kevin J. Rice
"""Check the documented Python example and public API coverage."""

import asyncio
import re
import sys
from pathlib import Path

import ricemath_units_glue as glue

ROOT = Path(__file__).resolve().parents[2]


def _expected(path: str, example: str) -> str:
    text = (ROOT / path).read_text()
    marker = f"<!-- expected output of {example} -->"
    block = re.search(re.escape(marker) + r"\s*```text\n(.*?)```", text, re.DOTALL)
    assert block is not None, f"missing expected output in {path}"
    assert block.group(1).strip(), f"empty expected output in {path}"
    return block.group(1)


async def _run_example() -> str:
    process = await asyncio.create_subprocess_exec(
        sys.executable,
        str(ROOT / "python/examples/example.py"),
        cwd=ROOT,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=10)
    assert process.returncode == 0, stderr.decode()
    assert not stderr, stderr.decode()
    return stdout.decode()


def test_example_matches_python_and_c_docs() -> None:
    """Given the example, when run, then its output equals both documented nonempty blocks."""
    expected = _expected("docs/python.md", "python/examples/example.py")
    assert expected == _expected("docs/c-api.md", "capi/examples/example.c")
    assert asyncio.run(_run_example()) == expected


def test_python_doc_sections_and_exports() -> None:
    """Given the guide, when inspected, then required sections and all exports are documented."""
    document = (ROOT / "docs/python.md").read_text()
    sections = re.findall(r"^## (.+)$", document, re.MULTILINE)
    assert {"Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"} <= set(
        sections
    )
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    table = "\n".join(line for line in api.splitlines() if line.startswith("|"))
    names = set(re.findall(r"`(\w+)`", table))
    assert set(glue.__all__) <= names, set(glue.__all__) - names
