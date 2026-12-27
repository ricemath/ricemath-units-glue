# Copyright (c) 2026 Kevin J. Rice
"""Given bulk calls with statistics, verify them against a second pass over stored results."""

import math
import runpy
from array import array
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Any, cast

import pyrmathunitsglue
import pytest
from pyrmathunitsglue._bulk_stats import ColumnStatistics

glue: Any = pyrmathunitsglue
np: Any = pytest.importorskip("numpy")
VALUES = [1.0, 4.0, math.nan, 2.5, 9.0, math.nan, 7.0, 3.0, 8.0, 0.5]
ZERO = [0.0]


def _inputs(values: list[float]) -> list[Any]:
    return [np.array(values), np.array(ZERO), np.array(ZERO)]


def test_summary_equals_second_pass() -> None:
    """Given failed rows, when summary=True, then it equals a second pass and failures count."""
    (results,), status, (stats,) = glue.call_array("convert", _inputs(VALUES), summary=True)
    good = [float(x) for x, s in zip(results, status, strict=True) if s == 0]
    view = stats.summary
    assert (view.count, view.failed) == (len(good), len(VALUES) - len(good))
    assert view.mean == pytest.approx(sum(good) / len(good))
    assert view.std_dev == pytest.approx(float(np.std(good, ddof=1)))
    assert view.minimum[1] == min(good)
    assert view.maximum[1] == max(good)
    out, codes = array("d", [0.0] * len(VALUES)), array("i", [0] * len(VALUES))
    (batch,) = glue.call_batch(
        "convert",
        [array("d", VALUES), array("d", ZERO), array("d", ZERO)],
        [out],
        codes,
        summary=True,
    )
    assert batch.summary == view


def test_statistics_only() -> None:
    """Given values=False, when the call runs, then no result array is made, same statistics."""
    full = glue.call_array("convert", _inputs(VALUES), summary=True)[2][0].summary
    results, status, (stats,) = glue.call_array(
        "convert", _inputs(VALUES), summary=True, values=False
    )
    assert results is None
    assert status is None
    assert stats.summary == full


def test_plain_call_unchanged() -> None:
    """Given no statistics keyword, when the call runs, then the return value has no stats."""
    out = glue.call_array("convert", _inputs(VALUES))
    assert len(out) == 2
    plain, codes = out
    again, _ = glue.call_array("convert", _inputs(VALUES), summary=True)[:2]
    assert plain[0].tobytes() == again[0].tobytes()
    o, c = array("d", [0.0] * 10), array("i", [0] * 10)
    assert (
        glue.call_batch("convert", [array("d", VALUES), array("d", ZERO), array("d", ZERO)], [o], c)
        is None
    )
    assert o.tobytes() == plain[0].tobytes()
    assert list(c) == list(codes)


def test_limits_histogram_groups() -> None:
    """Given limits, histogram and groups, when it runs, then counts equal a second pass."""
    ids = [i % 3 for i in range(len(VALUES))]
    (results,), status, (stats,) = glue.call_array(
        "convert", _inputs(VALUES), limits=[2.0, 8.0], histogram=(0.0, 10.0, 5), groups=ids
    )
    good = [(i, float(x)) for i, (x, s) in enumerate(zip(results, status, strict=True)) if s == 0]
    assert stats.limits == [
        (lim, sum(x < lim for _, x in good), sum(x >= lim for _, x in good)) for lim in (2.0, 8.0)
    ]
    counts, below, above = stats.histogram
    assert counts == [sum(2 * b <= x < 2 * b + 2 for _, x in good) for b in range(5)]
    assert (below, above) == (0, 0)
    for g, view in enumerate(stats.groups):
        rows = [x for i, x in good if ids[i] == g]
        assert view.count == len(rows)
        assert view.failed == sum(1 for i in range(len(VALUES)) if ids[i] == g) - len(rows)


def test_chunks_agree_with_one_call() -> None:
    """Given chunks with first_row, when stats continue, then they agree with one call."""
    whole = glue.call_array("convert", _inputs(VALUES), summary=True)[2][0].summary
    stats = None
    for start in range(0, len(VALUES), 4):
        chunk = VALUES[start : start + 4]
        stats = glue.call_array(
            "convert", _inputs(chunk), summary=True, first_row=start, stats=stats, values=False
        )[2]
    assert stats is not None
    got = stats[0].summary
    assert got is not None
    assert got.maximum == whole.maximum == (4, 9.0)
    assert got.minimum == whole.minimum
    assert (got.count, got.failed) == (whole.count, whole.failed)
    assert got.mean == pytest.approx(whole.mean)


def test_merge_of_four_threads() -> None:
    """Given rows on four threads, when merged, then the result agrees with one call."""
    rows = VALUES * 3
    whole = glue.call_array("convert", _inputs(rows), summary=True)[2][0].summary
    starts = [0, 8, 16, 24]

    def part(start: int) -> ColumnStatistics:
        chunk = rows[start : start + 8] if start < 24 else rows[start:]
        return cast(
            "ColumnStatistics",
            glue.call_array("convert", _inputs(chunk), summary=True, first_row=start, values=False)[
                2
            ][0],
        )

    with ThreadPoolExecutor(4) as pool:
        parts = list(pool.map(part, starts))
    for other in parts[1:]:
        parts[0].merge(other)
    got = parts[0].summary
    assert got is not None
    assert got.minimum is not None
    assert got.maximum is not None
    assert (got.count, got.failed) == (whole.count, whole.failed)
    assert got.minimum[1] == whole.minimum[1]
    assert got.maximum[1] == whole.maximum[1]
    assert got.mean == pytest.approx(whole.mean)
    assert got.std_dev == pytest.approx(whole.std_dev)
    other_shape = glue.call_array("convert", _inputs(rows), limits=[1.0])[2][0]
    with pytest.raises(ValueError, match="wrong"):
        parts[0].merge(other_shape)


def test_empty_results() -> None:
    """Given zero rows or only failed rows, then counts are right and nothing raises."""
    only_bad = glue.call_array("convert", _inputs([math.nan, math.nan]), summary=True)[2][0]
    assert (only_bad.summary.count, only_bad.summary.failed) == (0, 2)
    assert only_bad.summary.mean is None
    assert only_bad.summary.minimum is None
    empty = glue.call_array("convert", _inputs([]), summary=True)[2][0].summary
    assert (empty.count, empty.failed) == (0, 0)


def test_bad_options() -> None:
    """Given bad options, when the call runs, then ValueError names the problem."""
    with pytest.raises(ValueError, match="limits"):
        glue.call_array("convert", _inputs(VALUES), limits=[0.0] * 17)
    with pytest.raises(ValueError, match="bins"):
        glue.call_array("convert", _inputs(VALUES), histogram=(0.0, 1.0, 0))


def test_guide_example_runs(tmp_path: Path) -> None:
    """Given the guide, when its Python statistics example runs, then its asserts hold."""
    guide = Path(__file__).resolve().parents[2] / "docs/guide/bulk-data.md"
    text = guide.read_text(encoding="utf-8")
    block = text.split("## Statistics in the same call (Python)")[1].split("```python\n")[1]
    code = block.split("```")[0]
    script = tmp_path / "guide_example.py"
    script.write_text(code, encoding="utf-8")
    runpy.run_path(str(script))
