# Copyright (c) 2026 Kevin J. Rice
"""Given the number forms of docs/number-forms.tsv, each form of this language is called once."""

from fractions import Fraction
from pathlib import Path

import numpy as np
import pyrmathunitsglue as glue
import pytest

ROOT = Path(__file__).resolve().parents[2]
EXACT = 2**53 + 1


def rows() -> list[dict[str, str]]:
    """Return the rows of the joined list as dictionaries."""
    lines = (ROOT / "docs/number-forms.tsv").read_text().splitlines()
    head = lines[0].split("\t")
    return [dict(zip(head, line.split("\t"), strict=False)) for line in lines[1:]]


def call(name: str, value: float | Fraction | np.float32) -> float | np.float32:
    """Call `convert` or `convert_text` with the example of the list, the value replaced."""
    if name == "convert":
        return glue.convert(value, glue.parse_unit("m"), glue.parse_unit("km"))
    return glue.convert_text(value, "m", "km")


EXAMPLE = {"convert": 32.0, "convert_text": 1000.0}
SINGLE = {"convert": glue.convert_f32, "convert_text": glue.convert_text_f32}


def test_every_form_of_the_list_is_here_or_has_a_reason() -> None:
    """Given a form in the list, when it is missing here, then the README says why."""
    page = (ROOT / "python/README.md").read_text()
    for row in rows():
        for form in ("f32", "ratio", "integer"):
            if row[form] in {"-", ""}:
                continue
            name = row["function"]
            here = name in EXAMPLE or (name == "convert_table" and form == "f32")
            assert here or f"`{name}`" in page, f"{name} {form}: no form and no reason"
    assert "## Number types" in page


@pytest.mark.parametrize("name", ["convert", "convert_text"])
def test_each_form_matches_the_plain_function(name: str) -> None:
    """Given the example, when each form runs, then it equals the plain function."""
    plain = call(name, EXAMPLE[name])
    assert call(name, int(EXAMPLE[name])) == plain
    assert call(name, Fraction(int(EXAMPLE[name]))) == plain
    single = call(name, np.float32(EXAMPLE[name]))
    assert type(single) is np.float32
    args = (glue.parse_unit("m"), glue.parse_unit("km")) if name == "convert" else ("m", "km")
    assert single == np.float32(SINGLE[name](EXAMPLE[name], *args))


@pytest.mark.parametrize("name", ["convert", "convert_text"])
def test_a_fraction_gives_the_rounded_exact_value(name: str) -> None:
    """Given 1/3, when the ratio form runs, then it equals the plain function of 1/3 rounded."""
    assert call(name, Fraction(1, 3)) == pytest.approx(call(name, 1 / 3), rel=1e-15)


@pytest.mark.parametrize("name", ["convert", "convert_text"])
def test_an_integer_that_a_float_cannot_hold_is_an_error(name: str) -> None:
    """Given 2^53 + 1, when a rounded ratio form gets it, then the result is an error."""
    with pytest.raises(glue.InvalidInputError) as caught:
        call(name, EXACT)
    assert caught.value.kind == glue.ErrorKind.InvalidInput
    assert caught.value.name == "value"
    assert "whole values must fit f64 exactly" in caught.value.reason
    assert caught.value.status & 255 == int(glue.ErrorKind.InvalidInput)
    assert call(name, 2**53) == call(name, float(2**53))
    with pytest.raises(OverflowError):
        call(name, 2**70)


def test_a_denominator_of_zero_and_a_bool_are_refused() -> None:
    """Given a denominator of 0 or a bool, then Python refuses it."""
    with pytest.raises(ZeroDivisionError):
        Fraction(1, 0)
    with pytest.raises(TypeError):
        call("convert_text", bool(int("1")))


def test_a_value_above_the_range_of_f32_is_an_error() -> None:
    """Given a value above the f32 range, when the f32 form runs, then the result is an error."""
    with pytest.raises(glue.UnitsGlueError):
        glue.convert_text(np.float32(3.0e38), "km", "mm")
