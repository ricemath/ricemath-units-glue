"""Replay the f64 fixture rows through bridge.py: plain Python, no LibreOffice.

Usage: replay.py [LIBRARY]. A row passes at the tolerance of the other bindings
(route O bound; route X bound plus the distance of x from o) or when the error is the expected one.
"""

from __future__ import annotations

import importlib
import re
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Iterator
import sys

HERE = Path(__file__).absolute().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE.parent))
sys.path.insert(0, str(HERE.parent / "generated"))
bridge = importlib.import_module("bridge")

AFFINE = ("degC", "degF")
EPS = 2.220446049250313e-16
TINY = 2.2250738585072014e-308


def rows() -> Iterator[dict[str, str]]:
    """Yield the data rows of the fixture file as dictionaries."""
    path = ROOT / "tests" / "fixtures" / "values.tsv"
    header = None
    with path.open(encoding="utf-8") as f:
        for line in f:
            if line.startswith("#") or not line.strip():
                continue
            cells = line.rstrip("\n").split("\t")
            if header is None:
                header = cells
            else:
                yield {header[i]: cell for i, cell in enumerate(cells[: len(header)])}


def text_of(spec: str) -> str:
    """Return the unit expression of a fixture spec: items joined by a star, no prefix bar."""
    return "*".join(item.replace("|", "") for item in spec.split(" "))


def check(row: dict[str, str]) -> str | None:
    """Return None when the row passes, else a message."""
    function, units = row["function"], row["units"]
    if function == "factor_value":
        if units in AFFINE:
            return None  # the C struct API takes no affine unit (only the text functions do)
        result = bridge.call("factorValue", text_of(units))
    elif function in ("convert", "convert_text"):
        a, b = units.split(",")
        if function == "convert":
            a, b = text_of(a), text_of(b)
        result = bridge.call("convertText", float(row["value"]), a, b)
    else:
        return None
    error = row["error"]
    if error != "-":
        kind, name = re.split(r"[:@]", error)[0], error.partition(":")[2]
        want = "#" + re.sub(r"(?<!^)(?=[A-Z])", "_", kind).upper()
        if (
            isinstance(result, str)
            and result.startswith(want)
            and (not name or result.endswith(name))
        ):
            message = None
        else:
            message = f"want {error}, got {result!r}"
        return message
    return _check_value(row, result)


def _check_value(row: dict[str, str], result: float | str) -> str | None:
    if isinstance(result, str):
        return f"got {result}"
    o, scale, k = float(row["o"]), float(row["scale"]), float(row["k"])
    bound = k * (EPS * scale + TINY)
    if abs(result - o) > bound:
        x = row["x"]
        if x == "-" or abs(result - float(x)) > bound + abs(float(x) - o):
            return f"got {result!r}, want {o!r} +- {bound!r}"
    return None


def main(argv: list[str]) -> int:
    """Replay all rows; print the counts; return the exit code."""
    if argv:
        bridge.load(argv[0])
    done = bad = 0
    for row in rows():
        message = check(row)
        if row["function"] not in ("factor_value", "convert", "convert_text"):
            continue
        done += 1
        if message:
            bad += 1
            if bad <= 10:
                print(row["function"], row["value"], row["units"], message)
    print(f"replayed {done} rows, {bad} failed")
    return 1 if bad or done < 500 else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
