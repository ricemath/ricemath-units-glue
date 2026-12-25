"""Gate check of swift/README.md: check_swift_page.py <page> <example.swift> <example output>."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SKIP_ONLY = ("error_kind", "error_kind_name", "version")


def block(page: str, language: str, after: str) -> str:
    """The text of the first fenced block of a language after a heading."""
    start = page.index(after)
    match = re.compile(r"```" + language + r"\n(.*?)\n```", re.DOTALL).search(page, start)
    if match is None:
        raise SystemExit(f"swift page: no {language} block after {after}")
    return match.group(1) + "\n"


def header_functions() -> list[str]:
    """The names of the C functions of the header, without the prefix."""
    text = (ROOT / "capi/include/ricemath_unitsglue.h").read_text(encoding="utf-8")
    names = sorted(set(re.findall(r"\brm_unitsglue_([a-z0-9_]+)\(", text)))
    if not names:
        raise SystemExit("swift page: no function found in the C header")
    return names


def camel(name: str) -> str:
    """The Swift name of a C name without the f32 suffix."""
    head, *tail = name.split("_")
    return head + "".join(part.capitalize() for part in tail)


def main(page_path: str, source_path: str, output_path: str) -> None:
    """Compare the page with the example, its output and the header."""
    page = Path(page_path).read_text(encoding="utf-8")
    if block(page, "swift", "## Example") != Path(source_path).read_text(encoding="utf-8"):
        raise SystemExit("swift page: the program differs from the page")
    if block(page, "text", "## Example") != Path(output_path).read_text(encoding="utf-8"):
        raise SystemExit("swift page: the output differs from the page")
    for word in ("## Release notes", "## Errors", "## Install", "## Functions", "not in this release"):
        if word not in page:
            raise SystemExit(f"swift page: lacks {word}")
    for word in ("Swift (under construction)", "Maven Central", "Packagist", "NuGet", "Swift package index"):
        if word in page:
            raise SystemExit(f"swift page: says {word}")
    rows = set(re.findall(r"^\| `(\w+)` \|", page, re.MULTILINE))
    for name in header_functions():
        if name in SKIP_ONLY or name.endswith("_f32"):
            continue
        if camel(name) not in rows:
            raise SystemExit(f"swift page: the table has no line for {camel(name)}")
    print(f"Swift page: program and output equal the page; {len(rows)} table lines")


if __name__ == "__main__":
    main(*sys.argv[1:4])
