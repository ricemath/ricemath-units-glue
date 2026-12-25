# Copyright (c) 2026 Kevin J. Rice
"""Four threads replay the fixture rows with the same bits as one thread; the GIL stays off."""

import importlib
import sys
from concurrent.futures import ThreadPoolExecutor

import pyrmathunitsglue as glue
import pytest
from test_replay import read_lines
from test_threads import _call

WORKERS = 4


def test_four_threads_equal_one_thread_bits() -> None:
    """Given four threads, when they run the replay rows, then each result equals the serial one."""
    rows, end = read_lines()
    if not rows or end != len(rows):
        pytest.fail(f"R rows {len(rows)} disagree with END {end}")
    serial = [_call(row) for row in rows]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        for row, expected, actual in zip(rows, serial, pool.map(_call, rows), strict=True):
            if actual != expected:
                pytest.fail(f"{row[:4]}: {actual!r} != {expected!r}")


def test_import_keeps_gil_state() -> None:
    """Given the GIL is off before the import, when the package loads, then the GIL stays off."""
    check = getattr(sys, "_is_gil_enabled", None)
    if check is None or check():
        pytest.skip("this Python runs with the GIL or has no sys._is_gil_enabled")
    importlib.reload(glue)
    if check() is not False:
        pytest.fail("the import turned the GIL on")
