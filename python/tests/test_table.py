# Copyright (c) 2026 Kevin J. Rice
"""Given the worked examples of `convert_table`, check counts, errors and bits against `convert_text`."""

import math
import struct

import pyrmathunitsglue as glue
import pytest


def _bits(x: float) -> int:
    """Return the IEEE bits of a double."""
    return int(struct.unpack("<Q", struct.pack("<d", x))[0])


def test_first_example() -> None:
    """Given 12 in, 3 ft, 250 cm, when converted to m, then 3 rows pass and none fails."""
    r = glue.convert_table(
        values=[12, 3, 250], from_units=["in", "ft", "cm"], to_unit="m"
    )
    for got, want in zip(r.values, [0.3048, 0.9144, 2.5], strict=True):
        assert got == pytest.approx(want, rel=1e-9)
    assert (r.converted, r.failed, r.first_failed) == (3, 0, None)
    assert r.errors == (None, None, None)


def test_second_example() -> None:
    """Given a table with two bad rows, then NaN and exception objects stand in their rows."""
    r = glue.convert_table(
        values=[68, 1, 2, 300], from_units=["degF", "kg", "xyz", "K"], to_unit="K"
    )
    assert r.values[0] == pytest.approx(293.15, rel=1e-9)
    assert r.values[3] == pytest.approx(300.0, rel=1e-9)
    assert math.isnan(r.values[1]) and math.isnan(r.values[2])
    assert isinstance(r.errors[1], glue.DimensionMismatchError)
    assert isinstance(r.errors[2], glue.UnknownUnitError)
    assert (r.converted, r.failed, r.first_failed) == (2, 2, 1)


def test_bits_equal_convert_text() -> None:
    """Given the good rows, then each value has the bits of the single function."""
    values, units = [12.0, 3.0, 250.0, 68.0], ["in", "ft", "cm", "degF"]
    r = glue.convert_table(values=values, from_units=units, to_unit="m")
    for got, value, text, err in zip(r.values, values, units, r.errors, strict=True):
        if err is None:
            assert _bits(got) == _bits(glue.convert_text(value, text, "m"))


def test_invalid_input_names_the_argument() -> None:
    """Given lists of different length, then InvalidInputError names `from_units`."""
    with pytest.raises(glue.InvalidInputError) as info:
        glue.convert_table(values=[1.0, 2.0], from_units=["m"], to_unit="m")
    assert "from_units" in str(info.value)
    with pytest.raises(glue.UnitsGlueError):
        glue.convert_table(values=[1.0], from_units=["m"], to_unit="nope")


def test_not_finite_and_empty() -> None:
    """Given NaN and infinity, then each row fails and nothing panics; 0 rows is correct."""
    r = glue.convert_table(
        values=[math.nan, math.inf], from_units=["m", "m"], to_unit="ft"
    )
    assert (r.converted, r.failed, r.first_failed) == (0, 2, 0)
    assert all(isinstance(e, glue.InvalidInputError) for e in r.errors)
    e = glue.convert_table(values=[], from_units=[], to_unit="m")
    assert (e.values, e.converted, e.failed, e.first_failed) == ((), 0, 0, None)


def test_frozen_record() -> None:
    """Given a result, then it cannot change."""
    r = glue.convert_table(values=[1.0], from_units=["m"], to_unit="m")
    with pytest.raises(AttributeError):
        r.converted = 5  # type: ignore[misc]
