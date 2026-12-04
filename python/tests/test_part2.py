#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Given Rust core hex results, verify format, lookup, parse, and signature twins."""

import ctypes as ct
import os
import struct
from collections import Counter
from dataclasses import fields, is_dataclass
from pathlib import Path
from typing import TYPE_CHECKING, cast

import pytest
import ricemath_units_glue as glue
from ricemath_units_glue import _native as native

if TYPE_CHECKING:
    from collections.abc import Callable

_NAMES = [row[0] for row in native.PROTOTYPES[16:34:2]]
_FIRST, _LAST, _CASES = 8, 16, 2
_ROWS = []
_seen = Counter()
for _line in Path(os.environ["RICEMATH_UNITS_GLUE_RESULTS"]).read_text().splitlines():
    _row = _line.split("\t")
    if _row[0] != "R" or not _FIRST <= int(_row[2]) <= _LAST or _row[6] != "0":
        continue
    for _precision in ("exact", "f32") if _row[1] == "exact" else (_row[1],):
        _key = (_precision, _row[2])
        if _seen[_key] < _CASES:
            _ROWS.append([_row[0], _precision, *_row[2:]])
            _seen[_key] += 1


def _hex(text: str) -> list[float]:
    # Hex bits come from one Rust core run, without calling the Python binding.
    return [struct.unpack("<d", bytes.fromhex(h)[::-1])[0] for h in text.split(",")]


def _read(data: list[float], codec: str) -> object:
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


def _record(data: list[float], codec: str) -> object:
    constructors = {
        "u": (glue.Unit, "nbbbbv"),
        "r": (glue.Rational, "bb"),
        "c": (glue.Conversion, "rnr"),
    }
    if codec in constructors:
        constructor, fields = constructors[codec]
        prefix = [tuple(int(data.pop(0)) for _ in range(7))] if codec == "u" else []
        return cast("Callable[..., object]", constructor)(
            *prefix,
            *(_read(data, c) for c in fields),
        )
    if codec == "p":
        exponent = _read(data, "n")
        return glue.Prefix(
            cast("str", _read(data, "l")),
            cast("str", _read(data, "t")),
            cast("int", exponent),
        )
    if codec == "a":
        role, unit = _read(data, "n"), _read(data, "u")
        krate, function, variant, name, stated, expression = (
            cast("str", _read(data, "l")) for _ in range(6)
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
    return tuple(_read(data, "a") for _ in range(int(data.pop(0))))


@pytest.mark.parametrize("row", _ROWS)
def test_rust_bits(row: list[str]) -> None:
    """Given two core cases per twin, when bound, then all records and float bits agree."""
    _, precision, number, _, inputs, outputs, _, _ = row
    index, data = int(number) - 8, _hex(inputs)
    codecs = ("nnnnnnnn", "u", "t", "t", "t", "vlt", "llt", "lllt", "uu")
    args = [_read(data, c) for c in codecs[index]]
    if index == 0:
        args = [tuple(args[:7]), bytearray(cast("int", args[7]))]
    if index == len(_NAMES) - 1:
        args[0] = glue.Argument("", "", "", "", "", "", 0, cast("glue.Unit", args[0]))
    function = getattr(glue, _NAMES[index] + ("_f32" if precision == "f32" else ""))
    actual, expected = function(*args), _read(_hex(outputs), "ttupuvAac"[index])

    def bits(value: object) -> object:
        if isinstance(value, float):
            # f32 comparisons use struct.pack('<f', v), including nested unit values.
            return struct.pack("<f" if precision == "f32" else "<d", value)
        if is_dataclass(value) and not isinstance(value, type):
            return tuple(bits(getattr(value, field.name)) for field in fields(value))
        return tuple(bits(v) for v in value) if isinstance(value, tuple) else value

    if bits(actual) != bits(expected):
        pytest.fail(f"{actual!r} != {expected!r}")
    if index == 0 and cast("bytearray", args[1])[: len(actual.encode())] != actual.encode():
        pytest.fail("format_base did not write the caller buffer")


def test_case_coverage() -> None:
    """Given the Rust run, when selected, then every function has two cases per twin."""
    expected = {(kind, str(n)) for n in range(_FIRST, _LAST + 1) for kind in ("exact", "f32")}
    expected.remove(("exact", "13"))
    expected.add(("f64", "13"))
    if _seen.keys() != expected or any(count != _CASES for count in _seen.values()):
        pytest.fail(str(_seen))


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("module", ["format", "lookup", "parse", "signature"])
def test_error_details(module: str, suffix: str) -> None:
    """Given a module error, when called, then class and details equal the C call."""
    detail, count = native.Detail(), ct.c_size_t()
    text = "µm*?".encode()
    cases = {
        "format": ("format_base", ((0,) * 7, bytearray()), glue.InvalidInputError),
        "lookup": ("find_unit", ("?",), glue.UnknownUnitError),
        "parse": ("parse_unit", (text.decode(),), glue.UnitSyntaxError),
        "signature": ("arguments", ("?", "?", "?"), glue.InvalidInputError),
    }
    name, args, error_class = cases[module]
    raw = getattr(native.LIB, "rm_unitsglue_" + name + suffix)
    if module == "format":
        values = [(ct.c_int32 * 7)(), (ct.c_uint8 * 0)(), 0, ct.byref(count)]
    elif module == "signature":
        values = [b"?", 1] * 3 + [(raw.argtypes[-4]._type_ * 8)(), 8, ct.byref(count)]
    else:
        encoded = b"?" if module == "lookup" else text
        values = [encoded, len(encoded), ct.byref(raw.argtypes[-2]._type_())]
    code = raw(*values, ct.byref(detail))
    with pytest.raises(error_class) as caught:
        getattr(glue, name + suffix)(*args)
    error = caught.value
    if type(error) is not error_class:
        pytest.fail(str(type(error)))
    actual = error.status, error.name, error.reason, error.position
    expected = (
        code,
        detail.field.decode(),
        detail.reason.decode(),
        (code >> 8) - 1 if code >> 8 else None,
    )

    if actual != expected:
        pytest.fail(f"{actual!r} != {expected!r}")


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_buffer_boundaries_and_keywords(suffix: str) -> None:
    """Given a buffer boundary, when formatted by keyword, then only written bytes change."""
    format_base = getattr(glue, "format_base" + suffix)
    d = (1, -1, -2, 0, 0, 0, 0)
    large = bytearray(b"?" * 128)
    text = format_base(buf=large, d=d)
    exact = bytearray(len(text))
    if format_base(d, exact) != text or exact.decode() != text:
        pytest.fail("exact buffer did not hold the base form")
    if large[len(text) :] != b"?" * (len(large) - len(text)):
        pytest.fail("format_base overwrote its unwritten buffer tail")
    short = bytearray(b"?" * (len(text) - 1))
    with pytest.raises(glue.InvalidInputError):
        format_base(d, short)
    if short != b"?" * len(short):
        pytest.fail("format_base changed the buffer on failure")


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_unicode_and_records(suffix: str) -> None:
    """Given UTF-8 and argument records, when reused, then text and nested units survive."""
    find_unit = getattr(glue, "find_unit" + suffix)
    parse_unit = getattr(glue, "parse_unit" + suffix)
    prefix = getattr(glue, "find_prefix" + suffix)(symbol="µ")
    if prefix.symbol != "µ" or find_unit("µm") != parse_unit(text="um"):
        pytest.fail("UTF-8 byte lengths or prefix text were lost")
    sample = next(row for row in _ROWS if row[2] == "14")
    data = _hex(sample[4])
    krate, function, variant = (_read(data, codec) for codec in "llt")
    rows = getattr(glue, "arguments" + suffix)(krate=krate, function=function, variant=variant)
    for row in rows:
        found = getattr(glue, "find_argument" + suffix)(
            name=row.name,
            variant=row.variant,
            function=row.function,
            krate=row.krate,
        )
        if found != row:
            pytest.fail("argument text or nested unit was lost")
        if row.unit.offset_num:
            with pytest.raises(glue.InvalidInputError):
                getattr(glue, "check_argument" + suffix)(unit=row.unit, argument=row)
            continue
        conversion = getattr(glue, "check_argument" + suffix)(unit=row.unit, argument=row)
        identity = glue.Conversion(glue.Rational(1, 1), 0, glue.Rational(0, 1))
        if found != row or conversion != identity:
            pytest.fail("argument text, nested unit, or identity conversion was lost")
