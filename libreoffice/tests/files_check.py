"""Check XML syntax and each IDL method against the Python methods and xcu nodes.

Usage: files_check.py. Needs no LibreOffice and no library. Exit code 0 when all checks pass.
"""

from __future__ import annotations

import ast
import importlib
import json
import re
import sys
from pathlib import Path
from xml.parsers.expat import ExpatError, ParserCreate

SRC = Path(__file__).resolve().parent.parent
ROOT = SRC.parent
GEN = SRC / "generated"
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(GEN))
build_oxt = importlib.import_module("build_oxt")
unitsglue_table = importlib.import_module("unitsglue_table")


def _xml_nodes(text: bytes) -> set[str]:
    """Parse repository XML and collect the names of its node elements."""
    nodes = set()
    parser = ParserCreate(namespace_separator=" ")

    def start(name: str, attributes: dict[str, str]) -> None:
        if name.rsplit(" ", 1)[-1] == "node":
            nodes.add(
                next(
                    (
                        value
                        for key, value in attributes.items()
                        if key.rsplit(" ", 2)[-2:] == ["name", "oor"]
                    ),
                    "",
                )
            )

    # Expat consumes these options and callbacks while parsing.
    for name, value in (("namespace_prefixes", True), ("StartElementHandler", start)):
        setattr(parser, name, value)
    final = True
    parser.Parse(text, final)
    return nodes


def _xml_problems() -> list[str]:
    """Return a problem text for each XML file that is not well-formed."""
    problems = []
    description = build_oxt.DESCRIPTION.format(identifier="x", version="1")
    for name, text in (
        ("addin.xcu", None),
        ("manifest", build_oxt.MANIFEST),
        ("description", description),
    ):
        try:
            if text is None:
                _xml_nodes((GEN / name).read_bytes())
            else:
                _xml_nodes(text.encode())
        except (ExpatError, OSError) as e:
            problems.append(f"{name} is not well-formed: {e}")
    return problems


def _method_problems(methods: list[str]) -> list[str]:
    """Report IDL methods that lack an xcu node, table row or function."""
    problems = []
    nodes = _xml_nodes((GEN / "addin.xcu").read_bytes())
    tree = ast.parse((SRC / "bridge.py").read_text(encoding="utf-8"), feature_version=(3, 8))
    defs = {n.name for n in ast.walk(tree) if isinstance(n, ast.FunctionDef)}
    table = {f[1] for f in unitsglue_table.FUNCTIONS}
    for m in methods:
        snake = "".join("_" + c.lower() if c.isupper() else c for c in m)
        if m not in nodes:
            problems.append(f"IDL method {m} has no xcu node")
        if m not in table:
            problems.append(f"IDL method {m} is not in the Python table")
        if snake not in defs:
            problems.append(f"IDL method {m} has no Python function {snake} in bridge.py")
    return problems


def _coverage_problems() -> list[str]:
    """Return a problem text for each function that is neither offered nor listed with a reason."""
    problems = []
    text = (ROOT / "excel" / "generated" / "functions.json").read_text(encoding="utf-8")
    functions = json.loads(text)["functions"]
    offered = {f[0] for f in unitsglue_table.FUNCTIONS} | {s[0] for s in unitsglue_table.SKIPPED}
    problems.extend(
        f"function {f['id']} is neither offered nor listed with a reason"
        for f in functions
        if f["id"] not in offered
    )
    if len(functions) != len(offered):
        problems.append("the table has functions that excel/generated/functions.json has not")
    problems.extend(
        f"function {s[0]} is skipped with no reason" for s in unitsglue_table.SKIPPED if not s[1]
    )
    return problems


def main() -> int:
    """Run the checks and return the exit code."""
    idl = (GEN / "XAddIn.idl").read_text(encoding="utf-8")
    methods = re.findall(r"(\w+)\(\s*\[in\]", idl)
    problems = _xml_problems() + _method_problems(methods) + _coverage_problems()
    if build_oxt.version() not in (ROOT / "Cargo.toml").read_text(encoding="utf-8"):
        problems.append("version differs from Cargo.toml")
    for p in problems:
        print(p)
    print(f"files check: {len(methods)} methods, {len(problems)} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
