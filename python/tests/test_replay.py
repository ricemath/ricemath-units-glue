# Copyright (c) 2026 Kevin J. Rice
"""Given the Rust fixture results, replay every row through the Python package with equal bits."""

import os
import struct
from collections.abc import Callable
from dataclasses import fields, is_dataclass
from pathlib import Path
from typing import cast

import pyrmathunitsglue as glue
import pytest

RESULTS_VARIABLE = "RICEMATH_UNITS_GLUE_RESULTS"
MAX_REPORTED = 10
LINE_FIELDS = 8

# Function number -> (package function, argument codecs, result codec).
# Codecs: u unit, r rational, c conversion, n integer, v float, b 128 bit integer,
# l length-prefixed text, t text to the end, p prefix, a argument, A list of arguments.
# The integer arguments are the positions of the codec `n` (power, root, format_base).
TABLE: dict[int, tuple[str, str, str]] = {
    0: ("product", "uu", "u"),
    1: ("quotient", "uu", "u"),
    2: ("power", "un", "u"),
    3: ("root", "un", "u"),
    4: ("factor_value", "u", "v"),
    5: ("conversion", "uu", "c"),
    6: ("convert", "vuu", "v"),
    7: ("convert_exact", "ruu", "r"),
    8: ("format_base", "nnnnnnnn", "t"),
    9: ("symbol_of", "u", "t"),
    10: ("find_unit", "t", "u"),
    11: ("find_prefix", "t", "p"),
    12: ("parse_unit", "t", "u"),
    13: ("convert_text", "vlt", "v"),
    14: ("arguments", "llt", "A"),
    15: ("find_argument", "lllt", "a"),
    16: ("check_argument", "uu", "c"),
}
_CAUGHT = (TypeError, ValueError, OverflowError, AttributeError, KeyError, struct.error)


def results_path() -> Path:
    """Return the results file of the pytest step, or fail and name the variable."""
    value = os.environ.get(RESULTS_VARIABLE)
    if not value:
        pytest.fail(f"{RESULTS_VARIABLE} is not set: it names the file fixture_results.tsv")
    return Path(value)


def read_lines() -> tuple[list[list[str]], int | None]:
    """Return the split `R` lines and the count of the `END` line (None when it is missing)."""
    rows: list[list[str]] = []
    end: int | None = None
    for line in results_path().read_text().splitlines():
        if line.startswith("R\t"):
            rows.append(line.split("\t"))
        elif line.startswith("END "):
            end = int(line.split()[1])
    return rows, end


def decode_hex(text: str) -> list[float]:
    """Decode comma separated 16 digit hex bit patterns of f64 values (`-` is empty)."""
    # The bits come from the Rust core run, not from the Python package.
    if text == "-":
        return []
    return [struct.unpack("<d", bytes.fromhex(h)[::-1])[0] for h in text.split(",")]


def _record(data: list[float], codec: str) -> object:
    constructors = {
        "u": (glue.Unit, "nbbbbv"),
        "r": (glue.Rational, "bb"),
        "c": (glue.Conversion, "rnr"),
    }
    if codec in constructors:
        constructor, layout = constructors[codec]
        prefix = [tuple(int(data.pop(0)) for _ in range(7))] if codec == "u" else []
        return cast("type", constructor)(*prefix, *(read_value(data, c) for c in layout))
    if codec == "p":
        exponent = read_value(data, "n")
        symbol, name = read_value(data, "l"), read_value(data, "t")
        return glue.Prefix(cast("str", symbol), cast("str", name), cast("int", exponent))
    if codec == "a":
        role, unit = read_value(data, "n"), read_value(data, "u")
        krate, function, variant, name, stated, expression = (
            cast("str", read_value(data, "l")) for _ in range(6)
        )
        return glue.Argument(
            krate,
            function,
            variant,
            name,
            stated,
            expression,
            cast("int", role),
            cast("glue.Unit", unit),
        )
    return tuple(read_value(data, "a") for _ in range(int(data.pop(0))))


def read_value(data: list[float], codec: str) -> object:
    """Take one value of the codec from the front of the decoded list."""
    if codec in "nv":
        return int(data.pop(0)) if codec == "n" else data.pop(0)
    if codec == "b":
        limbs, data[:4] = data[:4], []
        number = sum(int(v) << (32 * i) for i, v in enumerate(limbs))
        return number - (1 << 128) if number >> 127 else number
    if codec in "tl":
        size = int(data.pop(0)) if codec == "l" else len(data)
        values, data[:size] = data[:size], []
        return bytes(int(v) for v in values).decode()
    return _record(data, codec)


def bits(value: object, precision: str) -> object:
    """Reduce a result to comparable values: floats become their packed bit patterns."""
    if isinstance(value, float):
        return struct.pack("<f" if precision == "f32" else "<d", value)
    if is_dataclass(value) and not isinstance(value, type):
        return tuple(bits(getattr(value, f.name), precision) for f in fields(value))
    if isinstance(value, tuple):
        return tuple(bits(v, precision) for v in value)
    return value


def decode_arguments(number: int, inputs: str) -> list[object]:
    """Decode the argument columns of one line into the arguments of the package function."""
    data = decode_hex(inputs)
    args = [read_value(data, codec) for codec in TABLE[number][1]]
    name = TABLE[number][0]
    if name == "format_base":  # the layout is seven exponents, then the buffer size
        args = [tuple(args[:7]), bytearray(cast("int", args[7]))]
    if name == "check_argument":
        args[0] = glue.Argument("", "", "", "", "", "", 0, cast("glue.Unit", args[0]))
    return args


def _error_difference(
    row: list[str],
    function: Callable[..., object],
    args: list[object],
) -> str | None:
    status, detail = int(row[6]), row[7]
    try:
        function(*args)
    except glue.UnitsGlueError as error:
        expected = (status, "" if detail == "-" else detail)
        if (error.status, error.name) != expected:
            return f"error {(error.status, error.name)!r} != {expected!r}"
        return None
    return f"no error, expected status {status} {detail}"


def replay_line(row: list[str]) -> str | None:
    """Replay one split `R` line through the package; return the difference or None."""
    if len(row) != LINE_FIELDS:
        return f"bad line: {len(row)} fields"
    _, kind, number_text, case, inputs, outputs, status, _ = row
    number = int(number_text)
    if number not in TABLE:
        return f"{kind} {number} {case}: function not in the table"
    name, _, result = TABLE[number]
    precision = "f32" if kind == "f32" else "f64"
    function = getattr(glue, name + ("_f32" if kind == "f32" else ""))
    where = f"{kind} {name} {case}"
    try:
        args = decode_arguments(number, inputs)
        if int(status):
            difference = _error_difference(row, function, args)
        else:
            actual = bits(function(*args), precision)
            expected = bits(read_value(decode_hex(outputs), result), precision)
            difference = None if actual == expected else f"{actual!r} != {expected!r}"
    except glue.UnitsGlueError as error:
        return f"{where}: unexpected error {error.status} {error.name}"
    except _CAUGHT as error:
        return f"{where}: {type(error).__name__}: {error}"
    return None if difference is None else f"{where}: {difference}"


def test_fixture_rows_replay() -> None:
    """Given fixture_results.tsv, when each line is replayed, then status, bits and detail agree."""
    rows, _ = read_lines()
    if not rows:
        pytest.fail(f"{results_path()} has no R lines")
    differences = [d for d in map(replay_line, rows) if d is not None]
    if differences:
        shown = "\n".join(differences[:MAX_REPORTED])
        pytest.fail(f"{len(differences)} of {len(rows)} lines differ; first ones:\n{shown}")


def test_every_function_covered() -> None:
    """Given the file, when counted, then every function has an entry and R count equals END."""
    rows, end = read_lines()
    # The package exports f64 and f32 forms of each table function (pyo3 module or ctypes layer).
    exported = {n for n in glue.__all__ if callable(getattr(glue, n)) and n[0].islower()}
    exported -= {"bulk_shape", "call_array", "call_batch"}  # bulk calls, not table functions
    exported -= {"convert_table"}  # whole-task call: tests/test_table.py replays it
    names = {entry[0] for entry in TABLE.values()}
    if exported != names | {n + "_f32" for n in names}:
        pytest.fail(f"the table names differ from the package functions: {sorted(exported)}")
    if end is None or end != len(rows):
        pytest.fail(f"R lines {len(rows)} != END {end}")
    seen = {int(row[2]) for row in rows}
    if seen != set(TABLE):
        pytest.fail(f"function numbers in the file {sorted(seen)} != table {sorted(TABLE)}")
