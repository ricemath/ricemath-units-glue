"""Gate check of notebooks/first_steps.ipynb: check_notebook.py [--notebook PATH].

Runs each code cell in plain Python with the package of the gate (python/pyrmathunitsglue over
the C library named by RICEMATH_UNITS_GLUE_LIB) and compares each stored text output. Numbers
agree to 1e-12 relative. Six library results are compared with exact fractions from the stated
definitions. Standard library only. Jupyter is not needed.
"""

import importlib
import json
import re
import sys
from fractions import Fraction
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "python"))
run_cell = importlib.import_module("notebook_cells").run_cell

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "notebooks" / "first_steps.ipynb"

REL = 1e-12
NUMBER = re.compile(r"-?\d+(?:\.\d*)?(?:[eE][-+]?\d+)?")

# (value, from unit, to unit, exact value): the exact values come from the definitions
# (1 ft = 0.3048 m, 1 mi = 1609.344 m, 5 ft = 1.524 m, the zero points of degF and degC,
# and 1 delta-degC = 1 K), not from a numeric run.
REFERENCES: list[tuple[float, str, str, Fraction]] = [
    (1.0, "ft", "m", Fraction(3048, 10000)),
    (2.0, "mi", "km", Fraction(3218688, 1000000)),
    (5.0, "ft", "m", Fraction(1524, 1000)),
    (32.0, "degF", "degC", Fraction(0)),
    (100.0, "degC", "degF", Fraction(212)),
    (1.0, "delta_degC", "K", Fraction(1)),
]


def stored_text(cell: dict[str, Any]) -> tuple[str, str | None]:
    """Return the stored printed text and the stored execute_result text of one code cell."""
    stdout = ""
    result = None
    outputs: list[dict[str, Any]] = cell.get("outputs", [])
    for output in outputs:
        if output["output_type"] == "stream":
            stdout += "".join(output["text"])
        elif output["output_type"] == "execute_result":
            result = output["data"]["text/plain"]
    return stdout, result


def same_text(stored: str, fresh: str) -> bool:
    """Return True when the texts agree, with numbers compared to 1e-12 relative."""
    if stored == fresh:
        return True
    stored_parts = NUMBER.split(stored)
    fresh_parts = NUMBER.split(fresh)
    if len(stored_parts) != len(fresh_parts):
        return False
    if any(a != b for a, b in zip(stored_parts, fresh_parts, strict=True)):
        return False
    pairs = zip(NUMBER.findall(stored), NUMBER.findall(fresh), strict=True)
    for a, b in pairs:
        x, y = float(a), float(b)
        if abs(x - y) > REL * max(abs(x), abs(y)):
            return False
    return True


def check_references(failures: list[str]) -> None:
    """Compare six library results with their exact values."""
    convert_text = importlib.import_module("pyrmathunitsglue").convert_text
    for value, source_unit, target_unit, exact in REFERENCES:
        got = convert_text(value, source_unit, target_unit)
        expected = float(exact)
        if abs(got - expected) > REL * max(abs(expected), 1.0):
            call = f"convert_text({value!r}, {source_unit!r}, {target_unit!r})"
            failures.append(f"reference {call} gives {got!r}, expected {expected!r}")


def main(argv: list[str]) -> int:
    """Check the stored outputs of the notebook; return 0 when they all agree."""
    path = DEFAULT
    if "--notebook" in argv:
        path = Path(argv[argv.index("--notebook") + 1])
    notebook = json.loads(path.read_text(encoding="utf-8"))
    failures: list[str] = []
    namespace: dict[str, object] = {"__name__": "__notebook__"}
    for number, cell in enumerate(notebook["cells"], start=1):
        if cell["cell_type"] != "code":
            continue
        label = f"cell {number} (id {cell['id']})"
        source = [line.rstrip("\n") for line in cell["source"]]
        try:
            stdout, value = run_cell(source, namespace)
        except (
            ArithmeticError,
            AttributeError,
            ImportError,
            LookupError,
            NameError,
            OSError,
            RuntimeError,
            SyntaxError,
            TypeError,
            ValueError,
        ) as error:
            failures.append(f"{label}: the cell raised {type(error).__name__}: {error}")
            continue
        stored_out, stored_value = stored_text(cell)
        if not same_text(stored_out, stdout):
            failures.append(f"{label}: stored printed text {stored_out!r} differs from {stdout!r}")
        if (stored_value is None) != (value is None) or (
            value is not None and stored_value is not None and not same_text(stored_value, value)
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
