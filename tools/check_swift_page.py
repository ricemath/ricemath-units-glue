"""Gate check of swift/README.md: check_swift_page.py <page> <example.swift> <example output>."""

import re
import sys
from pathlib import Path
from typing import NoReturn

ROOT = Path(__file__).resolve().parent.parent
FIXED = ("error_kind", "error_kind_name", "version")
HEADINGS = ("## Release notes", "## Errors", "## Install", "## Functions", "not in this release")
BANNED = (
    "Swift (under construction)",
    "Maven Central",
    "Packagist",
    "NuGet",
    "Swift package index",
)


def fail(message: str) -> NoReturn:
    """Print a message and stop with exit code 1."""
    sys.stderr.write("swift page: " + message + "\n")
    sys.exit(1)


def block(page: str, language: str, after: str) -> str:
    """Return the first fenced block of a language after a heading."""
    match = re.compile(r"```" + language + r"\n(.*?)\n```", re.DOTALL).search(
        page, page.index(after)
    )
    if match is None:
        fail("no " + language + " block after " + after)
    return match.group(1) + "\n"


def header_functions() -> list[str]:
    """Return the names of the C functions of the header, without the prefix."""
    text = (ROOT / "capi/include/ricemath_unitsglue.h").read_text(encoding="utf-8")
    names = sorted(set(re.findall(r"\brm_unitsglue_([a-z0-9_]+)\(", text)))
    if not names:
        fail("no function found in the C header")
    return names


def camel(name: str) -> str:
    """Return the Swift name of a C name without the f32 suffix."""
    head, *tail = name.split("_")
    return head + "".join(part.capitalize() for part in tail)


def main(page_path: str, source_path: str, output_path: str) -> None:
    """Compare the page with the example, its output and the header."""
    page = Path(page_path).read_text(encoding="utf-8")
    if block(page, "swift", "## Example") != Path(source_path).read_text(encoding="utf-8"):
        fail("the program differs from the page")
    if block(page, "text", "## Example") != Path(output_path).read_text(encoding="utf-8"):
        fail("the output differs from the page")
    fail_words = [word for word in BANNED if word in page]
    missing = [word for word in HEADINGS if word not in page]
    if missing or fail_words:
        fail("lacks " + ", ".join(missing) + "; says " + ", ".join(fail_words))
    rows = set(re.findall(r"^\| `(\w+)` \|", page, re.MULTILINE))
    unavailable = set(re.findall(r"^Unavailable: `rm_unitsglue_(\w+)`", page, re.MULTILINE))
    for name in header_functions():
        if name in unavailable:
            continue
        if name not in FIXED and not name.endswith("_f32") and camel(name) not in rows:
            fail("the table has no line for " + camel(name))
    sys.stdout.write(f"Swift page: program and output equal the page; {len(rows)} table lines\n")


if __name__ == "__main__":
    main(*sys.argv[1:4])
