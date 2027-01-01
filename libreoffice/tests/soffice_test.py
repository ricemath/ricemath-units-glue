"""Test with LibreOffice: install the .oxt in a temporary profile, convert a generated .fods to csv.

Usage: soffice_test.py EXTENSION.oxt. Reports missing office tools and
exits 1 when soffice or unopkg is not on PATH.
"""

from __future__ import annotations

import asyncio
import csv
import importlib
import locale
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import cast
from xml.sax.saxutils import quoteattr

HERE = Path(__file__).absolute().parent
sys.path.insert(0, str(HERE.parent))
sys.path.insert(0, str(HERE.parent / "generated"))
bridge = importlib.import_module("bridge")
unitsglue_table = importlib.import_module("unitsglue_table")

NS = (
    'xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" '
    'xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" '
    'xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" '
    'xmlns:of="urn:oasis:names:tc:opendocument:xmlns:of:1.2"'
)
PREFIX = "COM.RICEMATH.UNITSGLUE.ADDIN."
UNIT_ROW = "[.$C$1:.$O$1]"
ARG_ROW = "[.$C$2:.$V$2]"


def cases() -> tuple[
    list[tuple[str, list[str], list[object], int, int]], tuple[object, ...], tuple[object, ...]
]:
    """Return cases (method, formula arguments, Python arguments, row, column) and data."""
    unit_text = "m/s"
    unit_row = bridge.call("parseUnit", unit_text)[0]
    arg = bridge.call("findArgument", "ricemath-psychro", "calc_from_rel_hum", "si", "pressure")
    unit_cells = tuple(unit_row)
    arg_cells = tuple(arg[0])
    ref = {UNIT_ROW: (unit_cells,), ARG_ROW: (arg_cells,)}
    out = []

    def add(
        method: str, formulas: list[str], pyargs: list[object], row: int = 0, col: int = 0
    ) -> None:
        out.append((method, formulas, pyargs, row, col))

    for col in range(13):
        add("parseUnit", ['"m/s"'], ["m/s"], 0, col)
    add("product", ['"m"', '"s"'], ["m", "s"], 0, 1)
    add("product", [UNIT_ROW, '"s"'], [ref[UNIT_ROW], "s"], 0, 2)
    add("quotient", ['"m"', '"s"'], ["m", "s"], 0, 2)
    add("power", ['"m"', "3"], ["m", 3.0], 0, 1)
    add("root", ['"m^2"', "2"], ["m^2", 2.0], 0, 1)
    add("factorValue", ['"km"'], ["km"])
    add("factorValue", [UNIT_ROW], [ref[UNIT_ROW]])
    add("conversion", ['"ft"', '"m"'], ["ft", "m"], 0, 0)
    add("conversion", ['"ft"', '"m"'], ["ft", "m"], 0, 1)
    add("convert", ["2", '"km"', '"m"'], [2.0, "km", "m"])
    add("convertExact", ['"1/3"', '"km"', '"m"'], ["1/3", "km", "m"], 0, 0)
    add("convertExact", ['"1/3"', '"km"', '"m"'], ["1/3", "km", "m"], 0, 1)
    add("formatBase", ["[.$C$3:.$I$3]", "20"], [((1.0, 0, 0, 0, 0, 0, 0),), 20.0])
    add("symbolOf", ['"km"'], ["km"])
    add("findUnit", ['"km"'], ["km"], 0, 8)
    add("findPrefix", ['"k"'], ["k"], 0, 1)
    add("findPrefix", ['"k"'], ["k"], 0, 2)
    add("convertText", ["1", '"psi"', '"Pa"'], [1.0, "psi", "Pa"])
    add("convertText", ["25", '"degC"', '"K"'], [25.0, "degC", "K"])
    add(
        "arguments",
        ['"ricemath-psychro"', '"calc_from_rel_hum"', '"si"'],
        ["ricemath-psychro", "calc_from_rel_hum", "si"],
    )
    add(
        "findArgument",
        ['"ricemath-psychro"', '"calc_from_rel_hum"', '"si"', '"pressure"'],
        ["ricemath-psychro", "calc_from_rel_hum", "si", "pressure"],
        0,
        4,
    )
    add(
        "findArgument",
        ['"ricemath-psychro"', '"calc_from_rel_hum"', '"si"', '"pressure"'],
        ["ricemath-psychro", "calc_from_rel_hum", "si", "pressure"],
        0,
        19,
    )
    add("checkArgument", [ARG_ROW, '"Pa"'], [ref[ARG_ROW], "Pa"], 0, 0)
    add("checkArgument", [ARG_ROW, '"Pa"'], [ref[ARG_ROW], "Pa"], 0, 1)
    add("convertText", ["1", '"psi"', '"m"'], [1.0, "psi", "m"])
    add("convertText", ["1", "[.$A$1000]", '"m"'], [1.0, None, "m"])
    for name in ("convert", "convert_u", "factor_value", "unknown"):
        add("bulkFind", ['"' + name + '"'], [name])
    for identifier in (0, 1, 2, 3, -1, 0.5):
        add("bulkShape", [str(identifier)], [identifier])
    return out, unit_cells, arg_cells


def cell(row: int, col: int, value: object) -> str:
    """Return a data cell; row and col retain the caller coordinate interface."""
    del row, col
    if isinstance(value, str):
        return (
            '<table:table-cell office:value-type="string"><text:p>'
            f"{value.replace('&', '&amp;')}</text:p></table:table-cell>"
        )
    number = float(cast("int | float", value))
    return f'<table:table-cell office:value-type="float" office:value="{number!r}"/>'


def fods(
    case_list: list[tuple[str, list[str], list[object], int, int]],
    unit_cells: tuple[object, ...],
    arg_cells: tuple[object, ...],
) -> str:
    """Return flat file text with data in columns C onward and formulas in column A."""
    pad = "<table:table-cell/><table:table-cell/>"
    rows = [
        "<table:table-row>"
        + pad
        + "".join(cell(0, i, v) for i, v in enumerate(unit_cells))
        + "</table:table-row>"
    ]
    rows.extend(
        (
            "<table:table-row>"
            + pad
            + "".join(cell(1, i, v) for i, v in enumerate(arg_cells))
            + "</table:table-row>",
            "<table:table-row>"
            + pad
            + "".join(cell(2, i, v) for i, v in enumerate((1, 0, 0, 0, 0, 0, 0)))
            + "</table:table-row>",
        )
    )
    for method, formulas, _py, row, col in case_list:
        inner = PREFIX + method.upper() + "(" + ";".join(formulas) + ")"
        scalar = isinstance(bridge.call(method, *_py), (str, int, float))
        formula = "of:=" + inner if scalar else f"of:=INDEX({inner};{row + 1};{col + 1})"
        rows.append(
            "<table:table-row><table:table-cell "
            f"table:formula={quoteattr(formula)}/></table:table-row>"
        )
    body = "".join(rows)
    return (
        f'<?xml version="1.0" encoding="UTF-8"?>\n<office:document {NS} office:version="1.2" '
        'office:mimetype="application/vnd.oasis.opendocument.spreadsheet"><office:body><office:spreadsheet>'
        f'<table:table table:name="Sheet1">{body}</table:table>'
        "</office:spreadsheet></office:body></office:document>\n"
    )


def expected(method: str, pyargs: list[object], row: int, col: int) -> object:
    """Return the value that bridge.call gives at (row, col)."""
    result = bridge.call(method, *pyargs)
    if isinstance(result, str):
        return result
    if isinstance(result, (int, float)):
        return result
    return result[row][col] if isinstance(result[row], (tuple, list)) else result[row]


def same(actual: str, want: object) -> bool:
    """Compare a csv text with the expected value."""
    if isinstance(want, float):
        try:
            return abs(float(actual) - want) <= 1e-9 * max(1.0, abs(want))
        except ValueError:
            return False
    return actual == str(want)


async def _run_process(args: list[str]) -> subprocess.CompletedProcess[str]:
    """Run the resolved office tool with captured text and the existing timeout."""
    process = await asyncio.create_subprocess_exec(
        *args,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    capture = asyncio.ensure_future(process.communicate())
    done, _pending = await asyncio.wait((capture,), timeout=300)
    if not done:
        process.kill()
        stdout, stderr = await capture
        raise subprocess.TimeoutExpired(args, 300, output=stdout, stderr=stderr)
    stdout, stderr = capture.result()
    encoding = locale.getpreferredencoding(do_setlocale=False)
    return subprocess.CompletedProcess(
        args,
        await process.wait(),
        stdout.decode(encoding).replace("\r\n", "\n").replace("\r", "\n"),
        stderr.decode(encoding).replace("\r\n", "\n").replace("\r", "\n"),
    )


def main(argv: list[str]) -> int:
    """Run the test; return the exit code."""
    soffice, unopkg = shutil.which("soffice"), shutil.which("unopkg")
    if soffice is None or unopkg is None:
        for name, path in (("soffice", soffice), ("unopkg", unopkg)):
            if path is None:
                print(f"MISSING TOOL: {name}")
        return 1
    oxt = str(Path(argv[0]).absolute())
    if len(argv) > 1:
        bridge.load(argv[1])
    with tempfile.TemporaryDirectory() as tmp:
        profile = "-env:UserInstallation=file://" + str(Path(tmp) / "profile")
        run = asyncio.run(
            _run_process(
                [unopkg, "add", "-f", "-s", profile, oxt],
            )
        )
        if run.returncode != 0:
            print("unopkg failed:", run.stdout, run.stderr)
            return 1
        case_list, unit_cells, arg_cells = cases()
        path = Path(tmp) / "cells.fods"
        with path.open("w", encoding="utf-8") as f:
            f.write(fods(case_list, unit_cells, arg_cells))
        run = asyncio.run(
            _run_process(
                [
                    soffice,
                    "--headless",
                    "--norestore",
                    profile,
                    "--convert-to",
                    "csv",
                    "--outdir",
                    tmp,
                    str(path),
                ],
            )
        )
        out = Path(tmp) / "cells.csv"
        if run.returncode != 0 or not out.exists():
            print("soffice failed:", run.stdout, run.stderr)
            return 1
        with out.open(encoding="utf-8", newline="") as f:
            lines = list(csv.reader(f))
    offset = 3
    bad = 0
    covered = set()
    for i, (method, _f, pyargs, row, col) in enumerate(case_list):
        covered.add(method)
        actual = lines[offset + i][0] if offset + i < len(lines) else ""
        want = expected(method, pyargs, row, col)
        if not same(actual, want):
            bad += 1
            print(f"cell {offset + i + 1} {method}: got {actual!r}, want {want!r}")
    missing = [f[1] for f in unitsglue_table.FUNCTIONS if f[1] not in covered]
    if missing:
        print("functions with no cell:", missing)
        return 1
    print(f"LibreOffice test ran: {len(case_list)} cells, {bad} wrong")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
