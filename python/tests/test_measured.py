# Copyright (c) 2026 Kevin J. Rice
"""Given the Rust rows of measured conversions, replay them with equal bits and named errors."""

import math
import os
import struct
from pathlib import Path

import pytest

import pyrmathunitsglue as glue

VARIABLE = "RICEMATH_UNITS_GLUE_MEASURED"


def number(bits: str) -> float:
    """Return the float of 16 hex digits."""
    return struct.unpack(">d", bytes.fromhex(bits))[0]


def bits(value: float) -> str:
    """Return the 16 hex digits of a float."""
    return struct.pack(">d", value).hex()


def rows() -> list[list[str]]:
    """Return the rows of the Rust file, checked against its END line."""
    name = os.environ.get(VARIABLE)
    if not name:
        pytest.fail(f"{VARIABLE} is not set: it names the file measured_results.tsv")
    lines = Path(name).read_text().splitlines()
    assert lines[-1] == f"END {len(lines) - 1}"
    return [line.split("\t") for line in lines[:-1]]


def test_rows_replay() -> None:
    """Given the Rust rows, when Python converts each, then value and std_dev have equal bits."""
    table = rows()
    assert len(table) > 1000
    for _, source, target, value, deviation, status, out_value, out_dev in table:
        measured = glue.Measured(number(value), number(deviation))
        if status == "ok":
            got = glue.convert_text(measured, source, target)
            assert (bits(got.nominal), bits(got.std_dev)) == (out_value, out_dev)
        else:
            with pytest.raises(glue.InvalidInputError, match="std_dev"):
                glue.convert_text(measured, source, target)


def test_plain_call_is_unchanged() -> None:
    """Given a float, when it is converted, then the result is a float with the plain bits."""
    result = glue.convert_text(2.5, "km", "m")
    assert isinstance(result, float)
    assert bits(result) == bits(2500.0)
    assert (
        glue.convert_text(2.5, "km", "m")
        == glue.convert_text(glue.Measured(2.5, 0.0), "km", "m").nominal
    )


def test_zero_std_dev_is_exact() -> None:
    """Given std_dev 0, when it runs, then std_dev is 0 and the value is the plain value."""
    got = glue.convert_text(glue.Measured(68.0, 0.0), "degF", "degC")
    assert got.std_dev == 0.0
    assert bits(got.nominal) == bits(glue.convert_text(68.0, "degF", "degC"))


def test_temperature_difference_has_no_offset() -> None:
    """Given a temperature, when it is converted, then std_dev is scaled and no offset is added."""
    got = glue.convert_text(glue.Measured(68.0, 1.8), "degF", "degC")
    assert math.isclose(got.std_dev, 1.0, rel_tol=1e-12)
    assert math.isclose(got.nominal, 20.0, rel_tol=1e-12)
    kelvin = glue.convert_text(glue.Measured(25.0, 0.3), "degC", "K")
    assert math.isclose(kelvin.std_dev, 0.3, rel_tol=1e-12)


@pytest.mark.parametrize("bad", [-1.0, math.inf, -math.inf, math.nan])
def test_bad_std_dev_names_std_dev(bad: float) -> None:
    """Given a negative, infinite or NaN std_dev, when it runs, then the error names std_dev."""
    with pytest.raises(glue.InvalidInputError, match="std_dev"):
        glue.convert_text(glue.Measured(1.0, bad), "m", "km")
