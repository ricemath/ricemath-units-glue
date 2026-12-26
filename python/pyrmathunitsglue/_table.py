# Copyright (c) 2026 Kevin J. Rice
"""Whole-task call: convert a table of values, each with its own unit text, to one unit.

The table call has no formula of its own. Each row uses `convert_text`; the method and its
sources are in `docs/methods/whole_task.md` and the Rust doc of `whole_task::convert_table`.
"""

import importlib
import math
from collections.abc import Sequence
from dataclasses import dataclass
from types import SimpleNamespace
from typing import Any

_INVALID_INPUT = 1
_POSITIONS = {"values": 0, "from_units": 1, "to_unit": 2}


@dataclass(frozen=True, slots=True)
class TableResult:
    """The result of `convert_table`: one record for the whole table.

    Units: `values[i]` is in the unit `to_unit` of the call. A bad row has `math.nan` in
    `values` and its exception object (never raised) in `errors`; a good row has `None`.
    Example: `convert_table(values=[12.0], from_units=["in"], to_unit="m")` has
    `converted == 1`, `failed == 0` and `first_failed is None`.
    """

    values: tuple[float, ...]
    errors: tuple[Exception | None, ...]
    converted: int
    failed: int
    first_failed: int | None


def _package() -> Any:  # noqa: ANN401 - the package module is a dynamic export table
    """Return the package module (its functions are the ones of the loaded backend)."""
    return importlib.import_module(__package__ or "pyrmathunitsglue")


def _invalid(name: str, reason: str) -> Exception:
    """Return the `InvalidInputError` of the package that names the argument."""
    glue = _package()
    code = _INVALID_INPUT + 256 * (_POSITIONS[name] + 1)
    detail = SimpleNamespace(field=name.encode(), reason=reason.encode(), set=0)
    try:
        return glue.InvalidInputError(code, detail)  # type: ignore[no-any-return]
    except (TypeError, AttributeError):
        return glue.InvalidInputError(f"{name}: {reason}")  # type: ignore[no-any-return]


def convert_table(
    *, values: Sequence[float], from_units: Sequence[str], to_unit: str
) -> TableResult:
    """Convert `values[i]` from the unit text `from_units[i]` to the unit text `to_unit`.

    Units: the result values are in `to_unit`. A bad row does not stop the table.
    Raises `InvalidInputError` (names `from_units`) when the lists differ in length, and the
    parse error of `to_unit`. A measured input is not taken here: use `convert_text` with a
    `Measured` for each value.
    Example: `convert_table(values=[12.0, 3.0], from_units=["in", "ft"], to_unit="m")`.
    """
    glue = _package()
    if len(from_units) != len(values):
        raise _invalid("from_units", "must have the length of values")
    glue.parse_unit(to_unit)
    out: list[float] = []
    errors: list[Exception | None] = []
    first: int | None = None
    for index, (value, text) in enumerate(zip(values, from_units, strict=True)):
        try:
            out.append(float(glue.convert_text(float(value), text, to_unit)))
            errors.append(None)
        except glue.UnitsGlueError as err:
            out.append(math.nan)
            errors.append(err)
            first = index if first is None else first
    failed = sum(e is not None for e in errors)
    return TableResult(tuple(out), tuple(errors), len(out) - failed, failed, first)
