# Copyright (c) 2026 Kevin J. Rice
"""Given Rust core hex results, verify format, lookup, parse, and signature twins."""

import ctypes as ct
import os
import struct
from collections import Counter
from pathlib import Path

import pytest
import ricemath_units_glue as glue
from ricemath_units_glue import _native as native

_NAMES = [row[0] for row in native.PROTOTYPES[16:34:2]]
_ROWS = []
_seen = Counter()
for _line in Path(os.environ["RICEMATH_UNITS_GLUE_RESULTS"]).read_text().splitlines():
    _row = _line.split("\t")
    if _row[0] != "R" or not 8 <= int(_row[2]) <= 16 or _row[6] != "0":
        continue
    for _precision in ("exact", "f32") if _row[1] == "exact" else (_row[1],):
        _key = (_precision, _row[2])
        if _seen[_key] < 2:
            _ROWS.append([_row[0], _precision, *_row[2:]])
            _seen[_key] += 1


def _hex(text: str) -> list[float]:
    # Hex bits come from one Rust core run, without calling the Python binding.
    return [struct.unpack("<d", bytes.fromhex(h)[::-1])[0] for h in text.split(",")]


def _read(data: list[float], codec: str) -> object:
    if codec == "n":
        return int(data.pop(0))
    if codec == "v":
        return data.pop(0)
    if codec == "b":
        limbs, data[:4] = data[:4], []
        number = sum(int(v) << (32 * i) for i, v in enumerate(limbs))
        return number - (1 << 128) if number >> 127 else number
    if codec in "tl":
        size = int(data.pop(0)) if codec == "l" else len(data)
        values, data[:size] = data[:size], []
        return bytes(int(v) for v in values).decode()
    if codec == "u":
        return glue.Unit(
            tuple(int(data.pop(0)) for _ in range(7)), *(_read(data, c) for c in "nbbbbv")
        )
    if codec == "r":
        return glue.Rational(_read(data, "b"), _read(data, "b"))
    if codec == "c":
        return glue.Conversion(*(_read(data, c) for c in "rnr"))
    if codec == "p":
        exponent = _read(data, "n")
        return glue.Prefix(_read(data, "l"), _read(data, "t"), exponent)
    if codec == "a":
        role, unit = _read(data, "n"), _read(data, "u")
        return glue.Argument(*(_read(data, "l") for _ in range(6)), role, unit)
    return tuple(_read(data, "a") for _ in range(int(data.pop(0))))


@pytest.mark.parametrize("row", _ROWS)
def test_rust_bits(row: list[str]) -> None:
    """Given two core cases per twin, when bound, then all records and float bits agree."""
    _, precision, number, _, inputs, outputs, _, _ = row
    index, data = int(number) - 8, _hex(inputs)
    codecs = ("nnnnnnnn", "u", "t", "t", "t", "vlt", "llt", "lllt", "uu")
    args = [_read(data, c) for c in codecs[index]]
    if index == 0:
        args = [tuple(args[:7]), bytearray(args[7])]
    if index == 8:
        args[0] = glue.Argument("", "", "", "", "", "", 0, args[0])
    function = getattr(glue, _NAMES[index] + ("_f32" if precision == "f32" else ""))
    actual, expected = function(*args), _read(_hex(outputs), "ttupuvAac"[index])

    def bits(value: object) -> object:
        if isinstance(value, float):
            # f32 comparisons use struct.pack('<f', v), including nested unit values.
            return struct.pack("<f" if precision == "f32" else "<d", value)
        if hasattr(value, "__dataclass_fields__"):
            return tuple(bits(getattr(value, n)) for n in value.__dataclass_fields__)
        return tuple(bits(v) for v in value) if isinstance(value, tuple) else value

    assert bits(actual) == bits(expected)
    if index == 0:
        assert args[1][: len(actual.encode())] == actual.encode()


def test_case_coverage() -> None:
    """Given the Rust run, when selected, then every function has two cases per twin."""
    assert {number for _, number in _seen} == {str(n) for n in range(8, 17)}
    assert len(_seen) == 18
    assert all(count == 2 for count in _seen.values())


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
    assert type(error) is error_class
    assert (error.status, error.name, error.reason, error.position) == (
        code,
        detail.field.decode(),
        detail.reason.decode(),
        (code >> 8) - 1 if code >> 8 else None,
    )
