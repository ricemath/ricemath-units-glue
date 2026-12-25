"""Make notebooks/first_steps.ipynb from notebooks/first_steps.md: gen_notebook.py [--check].

The code cells run one after the other in one namespace. The printed text and the value of the
last expression are stored as the outputs. Standard library only. The same input gives the same bytes.
"""

import ast
import contextlib
import hashlib
import io
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "notebooks" / "first_steps.md"
TARGET = ROOT / "notebooks" / "first_steps.ipynb"
sys.path.insert(0, str(ROOT / "python"))


def parse(text):
    """Split the text into (kind, lines) blocks: kind is 'markdown' or 'code'."""
    blocks = []
    lines = text.splitlines()
    index = 0
    while index < len(lines):
        line = lines[index]
        if line.strip() == "":
            index += 1
            continue
        if line.startswith("```"):
            body = []
            index += 1
            while index < len(lines) and not lines[index].startswith("```"):
                body.append(lines[index])
                index += 1
            index += 1
            blocks.append(("code", body))
            continue
        body = []
        while index < len(lines) and lines[index].strip() and not lines[index].startswith("```"):
            body.append(lines[index])
            index += 1
        blocks.append(("markdown", body))
    return blocks


def run_code(lines):
    """Run one code cell in the shared namespace; return (stdout text, value repr or None)."""
    code = "\n".join(line for line in lines if not line.startswith("%")) + "\n"
    tree = ast.parse(code)
    last = None
    if tree.body and isinstance(tree.body[-1], ast.Expr):
        last = ast.Expression(tree.body.pop().value)
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        exec(compile(tree, "<cell>", "exec"), NAMESPACE)
        value = eval(compile(last, "<cell>", "eval"), NAMESPACE) if last is not None else None
    return out.getvalue(), None if value is None else repr(value)


NAMESPACE = {"__name__": "__notebook__"}


def cell_id(index, kind, lines):
    text = f"{index}\n{kind}\n" + "\n".join(lines)
    digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
    return digest[:16]


def split_source(lines):
    """Return the nbformat source list: every line ends with a newline except the last."""
    text = "\n".join(lines)
    if not text:
        return []
    parts = text.split("\n")
    return [part + "\n" for part in parts[:-1]] + [parts[-1]]


def build():
    cells = []
    count = 0
    for index, (kind, lines) in enumerate(parse(SOURCE.read_text(encoding="utf-8"))):
        cid = cell_id(index, kind, lines)
        if kind == "markdown":
            cells.append({"cell_type": "markdown", "id": cid, "metadata": {}, "source": split_source(lines)})
            continue
        count += 1
        stdout, value = run_code(lines)
        outputs = []
        if stdout:
            outputs.append({"name": "stdout", "output_type": "stream", "text": split_source(stdout.split("\n"))})
        if value is not None:
            outputs.append(
                {
                    "data": {"text/plain": value},
                    "execution_count": count,
                    "metadata": {},
                    "output_type": "execute_result",
                }
            )
        cells.append(
            {
                "cell_type": "code",
                "execution_count": count,
                "id": cid,
                "metadata": {},
                "outputs": outputs,
                "source": split_source(lines),
            }
        )
    notebook = {
        "cells": cells,
        "metadata": {
            "kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"},
            "language_info": {"name": "python"},
        },
        "nbformat": 4,
        "nbformat_minor": 5,
    }
    return json.dumps(notebook, indent=1, ensure_ascii=False, sort_keys=True) + "\n"


def main(argv):
    data = build()
    if "--check" in argv:
        stored = TARGET.read_text(encoding="utf-8") if TARGET.exists() else ""
        if stored != data:
            print("gen_notebook: notebooks/first_steps.ipynb is not the generated notebook")
            return 1
        print("gen_notebook: notebook is up to date")
        return 0
    TARGET.write_text(data, encoding="utf-8", newline="\n")
    print("gen_notebook: wrote notebooks/first_steps.ipynb")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
