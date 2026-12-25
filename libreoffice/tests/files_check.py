"""Check the files of the extension: XML well-formed, each IDL method has a Python method and an xcu node.

Usage: files_check.py. Needs no LibreOffice and no library. Exit code 0 when all checks pass.
"""

import ast
import json
import os
import re
import sys
import xml.dom.minidom

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.dirname(HERE)
ROOT = os.path.dirname(SRC)
sys.path.insert(0, os.path.join(ROOT, "tools"))
sys.path.insert(0, os.path.join(SRC, "generated"))
import build_oxt
import unitsglue_table


def main():
    """Run the checks and return the exit code."""
    problems = []
    gen = os.path.join(SRC, "generated")
    for name, text in (("addin.xcu", None), ("manifest", build_oxt.MANIFEST), ("description", build_oxt.DESCRIPTION.format(identifier="x", version="1"))):
        try:
            if text is None:
                xml.dom.minidom.parse(os.path.join(gen, name))
            else:
                xml.dom.minidom.parseString(text.encode())
        except Exception as e:
            problems.append("%s is not well-formed: %s" % (name, e))
    idl = open(os.path.join(gen, "XAddIn.idl"), encoding="utf-8").read()
    methods = re.findall(r"(\w+)\(\s*\[in\]", idl)
    xcu = xml.dom.minidom.parse(os.path.join(gen, "addin.xcu"))
    nodes = {n.getAttribute("oor:name") for n in xcu.getElementsByTagName("node")}
    tree = ast.parse(open(os.path.join(SRC, "bridge.py"), encoding="utf-8").read(), feature_version=(3, 8))
    defs = {n.name for n in ast.walk(tree) if isinstance(n, ast.FunctionDef)}
    snake = {m: "".join("_" + c.lower() if c.isupper() else c for c in m) for m in methods}
    table = {f[1] for f in unitsglue_table.FUNCTIONS}
    for m in methods:
        if m not in nodes:
            problems.append("IDL method %s has no xcu node" % m)
        if m not in table:
            problems.append("IDL method %s is not in the Python table" % m)
        if snake[m] not in defs:
            problems.append("IDL method %s has no Python function %s in bridge.py" % (m, snake[m]))
    functions = json.load(open(os.path.join(ROOT, "excel", "generated", "functions.json"), encoding="utf-8"))["functions"]
    offered = {f[0] for f in unitsglue_table.FUNCTIONS} | {s[0] for s in unitsglue_table.SKIPPED}
    for f in functions:
        if f["id"] not in offered:
            problems.append("function %s is neither offered nor listed with a reason" % f["id"])
    if len(functions) != len(offered):
        problems.append("the table has functions that excel/generated/functions.json has not")
    for s in unitsglue_table.SKIPPED:
        if not s[1]:
            problems.append("function %s is skipped with no reason" % s[0])
    cargo = open(os.path.join(ROOT, "Cargo.toml"), encoding="utf-8").read()
    if build_oxt.version() not in cargo:
        problems.append("version differs from Cargo.toml")
    for p in problems:
        print(p)
    print("files check: %d methods, %d problems" % (len(methods), len(problems)))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
