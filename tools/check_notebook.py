"""Gate check of notebooks/first_steps.ipynb: check_notebook.py [--notebook PATH].

Runs each code cell in plain Python with the package of the gate (python/pyrmathunitsglue over the C
library named by RICEMATH_UNITS_GLUE_LIB) and compares each stored text output. Numbers agree to 1e-12
relative. Six library results are compared with exact fractions from the stated definitions.
Standard library only. Jupyter is not needed.
"""

import ast
import code
import contextlib
import importlib
import io
import json
import re
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "notebooks" / "first_steps.ipynb"
sys.path.insert(0, str(ROOT / "python"))

REL = 1e-12
NUMBER = re.compile(r"-?\d+(?:\.\d*)?(?:[eE][-+]?\d+)?")

# (call, exact value): the exact values come from the definitions (1 ft = 0.3048 m, 1 mi = 1609.344 m,
# 5 ft = 1.524 m, the zero points of degF and degC, and 1 delta-degC = 1 K), not from a numeric run.
REFERENCES = [
    ("convert_text(1.0, 'ft', 'm')", Fraction(3048, 10000)),
    ("convert_text(2.0, 'mi', 'km')", Fraction(3218688, 1000000)),
    ("convert_text(5.0, 'ft', 'm')", Fraction(1524, 1000)),
    ("convert_text(32.0, 'degF', 'degC')", Fraction(0)),
    ("convert_text(100.0, 'degC', 'degF')", Fraction(212)),
    ("convert_text(1.0, 'delta_degC', 'K')", Fraction(1)),
]

class _CellRunner(code.InteractiveInterpreter):
    """Run compiled cell code in a namespace; errors are re-raised, not printed."""

    def showtraceback(self, *args, **kwargs):
        error = sys.exc_info()[1]
        if error is not None:
            raise error


def run_statements(tree, namespace):
    """Run the statements of a parsed cell in the shared namespace."""
    _CellRunner(namespace).runcode(compile(tree, "<cell>", "exec"))


def split_last_expression(tree):
    """Remove and return the last expression statement of a cell, or None."""
    last_stmt = tree.body[-1] if tree.body else None
    if isinstance(last_stmt, ast.Expr):
        tree.body.pop()
        return ast.Expression(last_stmt.value)
    return None


def run_cell(lines, namespace):
    """Run one code cell: return the printed text and the repr of the last expression, if any."""
    code = "\n".join(line for line in lines if not line.startswith("%")) + "\n"
    tree = ast.parse(code)
    last = split_last_expression(tree)
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        run_statements(tree, namespace)
        value = eval(compile(last, "<cell>", "eval"), namespace) if last is not None else None
    return out.getvalue(), None if value is None else repr(value)


def stored_text(cell):
    """Return the stored stdout text and the stored execute_result text of one code cell."""
    stdout = ""
    result = None
    for output in cell.get("outputs", []):
        if output["output_type"] == "stream":
            stdout += "".join(output["text"])
        elif output["output_type"] == "execute_result":
            result = output["data"]["text/plain"]
    return stdout, result


def same_text(stored, fresh):
    """True when the texts agree, with numbers compared to 1e-12 relative."""
    if stored == fresh:
        return True
    stored_parts = NUMBER.split(stored)
    fresh_parts = NUMBER.split(fresh)
    if len(stored_parts) != len(fresh_parts):
        return False
    if any(a != b for a, b in zip(stored_parts, fresh_parts)):
        return False
    for a, b in zip(NUMBER.findall(stored), NUMBER.findall(fresh)):
        x, y = float(a), float(b)
        if abs(x - y) > REL * max(abs(x), abs(y)):
            return False
    return True


def check_references(failures):
    convert_text = importlib.import_module("pyrmathunitsglue").convert_text

    namespace = {"convert_text": convert_text}
    for call, exact in REFERENCES:
        got = eval(call, namespace)
        expected = float(exact)
        if abs(got - expected) > REL * max(abs(expected), 1.0):
            failures.append(f"reference {call} gives {got!r}, expected {expected!r}")


def main(argv):
    path = DEFAULT
    if "--notebook" in argv:
        path = Path(argv[argv.index("--notebook") + 1])
    notebook = json.loads(path.read_text(encoding="utf-8"))
    failures = []
    namespace = {"__name__": "__notebook__"}
    for number, cell in enumerate(notebook["cells"], start=1):
        if cell["cell_type"] != "code":
            continue
        label = f"cell {number} (id {cell['id']})"
        try:
            stdout, value = run_cell(cell["source"] and [line.rstrip("\n") for line in cell["source"]], namespace)
        except (ArithmeticError, AttributeError, ImportError, LookupError, NameError, OSError,
                RuntimeError, SyntaxError, TypeError, ValueError) as error:  # the cell failed to run
            failures.append(f"{label}: the cell raised {type(error).__name__}: {error}")
            continue
        stored_out, stored_value = stored_text(cell)
        if not same_text(stored_out, stdout):
            failures.append(f"{label}: stored printed text {stored_out!r} differs from {stdout!r}")
        if (stored_value is None) != (value is None) or (
            value is not None and not same_text(stored_value, value)
        ):
            failures.append(f"{label}: stored value {stored_value!r} differs from {value!r}")
    check_references(failures)
    for line in failures:
        print("check_notebook: " + line)
    if failures:
        return 1
    print("check_notebook: stored outputs agree with the package")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
