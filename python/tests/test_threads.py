#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Compare concurrent fixture calls with independent serial calls."""

from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import pytest
import ricemath_units_glue as glue
from test_replay import TABLE, bits, decode_arguments, read_lines


MAX_SECONDS = 20


def _call(row: list[str]) -> object:
    number = int(row[2])
    precision = "f32" if row[1] == "f32" else "f64"
    name = TABLE[number][0] + ("_f32" if precision == "f32" else "")
    # Decode afresh so writable format_base buffers are never shared.
    args = decode_arguments(number, row[4])
    try:
        return "value", bits(getattr(glue, name)(*args), precision)
    except glue.UnitsGlueError as error:
        return "error", type(error), error.status, error.name


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when all rows run four times, then serial bits/errors agree in 20 s."""
    started = monotonic()
    rows, end = read_lines()
    if not rows or end != len(rows):
        pytest.fail(f"R rows {len(rows)} disagree with END {end}")
    if {int(row[2]) for row in rows} != set(TABLE):
        pytest.fail("thread inputs do not cover every operation")
    serial = [_call(row) for row in rows]
    # The C library has no state; each call makes its own detail struct,
    # and ctypes.CDLL releases the Python lock while the native call runs.
    with ThreadPoolExecutor(max_workers=8) as pool:
        for _ in range(4):
            for row, expected, actual in zip(rows, serial, pool.map(_call, rows), strict=True):
                if actual != expected:
                    pytest.fail(f"{row[:4]}: {actual!r} != {expected!r}")
    elapsed = monotonic() - started
    if elapsed >= MAX_SECONDS:
        pytest.fail(f"thread replay took {elapsed:.3f} s, limit {MAX_SECONDS} s")
