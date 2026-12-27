# Copyright (c) 2026 Kevin J. Rice
"""Statistics in a bulk call: the library computes them in the same pass (never a Python loop).

The statistics describe the results of the formula, not the uncertainty of the inputs. A failed
row is counted and left out of the mean, the limits and the histogram. A percentile from a
histogram is a range between two bin edges.

Sources: Welford (1962), Technometrics 4(3), 419-420, doi:10.1080/00401706.1962.10490022, and
Chan, Golub and LeVeque (1983), The American Statistician 37(3), 242-247,
doi:10.1080/00031305.1983.10483115 (locator missing, read none); the code is in the
`# References` of the Rust `call_batch_stats`.
"""

import ctypes as ct
import importlib
from dataclasses import dataclass
from typing import Any, cast

MAX_LIMITS = 16
MAX_BINS = 512
_BAD = {-6: "a statistics structure has a wrong size", -7: "a statistics part is wrong"}


class _Summary(ct.Structure):
    _fields_ = [("state", ct.c_uint64 * 10)]


class _Limit(ct.Structure):
    _fields_ = [("limit", ct.c_double), ("below", ct.c_uint64), ("at_or_above", ct.c_uint64)]


class _Stats(ct.Structure):
    _fields_ = [
        ("size", ct.c_size_t),
        ("summary", ct.POINTER(_Summary)),
        ("limits", ct.POINTER(_Limit)),
        ("limit_count", ct.c_size_t),
        ("hist_counts", ct.POINTER(ct.c_uint64)),
        ("hist_bins", ct.c_size_t),
        ("hist_low", ct.c_double),
        ("hist_high", ct.c_double),
        ("hist_below", ct.c_uint64),
        ("hist_above", ct.c_uint64),
        ("group_ids", ct.POINTER(ct.c_uint32)),
        ("group_id_count", ct.c_size_t),
        ("groups", ct.POINTER(_Summary)),
        ("group_count", ct.c_size_t),
    ]


def _library() -> ct.CDLL:
    return cast("ct.CDLL", importlib.import_module("._native", __package__).LIB)


@dataclass(frozen=True)
class SummaryView:
    """The summary of some rows: counts, mean, standard deviation, smallest and largest.

    `minimum` and `maximum` are `(row, value)` with the row number in the whole file; the mean,
    the standard deviation and these are `None` when no row gave a value.
    """

    count: int
    failed: int
    mean: float | None
    std_dev: float | None
    minimum: tuple[int, float] | None
    maximum: tuple[int, float] | None


def _view(summary: _Summary) -> SummaryView:
    lib = _library()
    ref = ct.byref(summary)
    mean, dev = ct.c_double(), ct.c_double()
    rows, values = [ct.c_uint64(), ct.c_uint64()], [ct.c_double(), ct.c_double()]
    got_mean = lib.rm_unitsglue_summary_mean(ref, ct.byref(mean)) == 0
    got_dev = lib.rm_unitsglue_summary_std_dev(ref, ct.byref(dev)) == 0
    low = lib.rm_unitsglue_summary_min(ref, ct.byref(rows[0]), ct.byref(values[0])) == 0
    high = lib.rm_unitsglue_summary_max(ref, ct.byref(rows[1]), ct.byref(values[1])) == 0
    return SummaryView(
        int(lib.rm_unitsglue_summary_count(ref)),
        int(lib.rm_unitsglue_summary_failed(ref)),
        mean.value if got_mean else None,
        dev.value if got_dev else None,
        (rows[0].value, values[0].value) if low else None,
        (rows[1].value, values[1].value) if high else None,
    )


def _init(summary: _Summary) -> None:
    _library().rm_unitsglue_summary_init(ct.byref(summary))


class ColumnStatistics:
    """The statistics of one result column. Pass it back as `stats=` to continue over chunks.

    Fields: `summary` (a `SummaryView` or `None`), `limits` (a list of `(limit, below,
    at_or_above)`), `histogram` (`(counts, below, above)` or `None`) and `groups` (a list of
    `SummaryView`). `merge(other)` joins the statistics of another part, for example another
    thread; both must have the same limits, the same histogram and the same groups.
    """

    def __init__(
        self,
        *,
        summary: bool,
        limits: object,
        histogram: object,
        groups: object,
    ) -> None:
        self._summary = _Summary() if summary else None
        if self._summary is not None:
            _init(self._summary)
        values = [*cast("list[float]", limits or [])]
        if len(values) > MAX_LIMITS:
            message = f"at most {MAX_LIMITS} limits"
            raise ValueError(message)
        self._limits = (_Limit * max(len(values), 1))(*(_Limit(v, 0, 0) for v in values))
        self._nlimits = len(values)
        self._edges: tuple[float, float, int] | None = None
        self._counts = (ct.c_uint64 * 1)()
        if histogram is not None:
            low, high, bins = cast("tuple[float, float, int]", histogram)
            if not 1 <= bins <= MAX_BINS:
                message = f"the histogram has 1 to {MAX_BINS} bins"
                raise ValueError(message)
            self._edges = (low, high, bins)
            self._counts = (ct.c_uint64 * bins)()
        self._ids: ct.Array[ct.c_uint32] | None = None
        self._summaries: ct.Array[_Summary] | None = None
        self._ngroups = 0
        if groups is not None:
            self.set_groups(groups)
        self.struct = _Stats()
        self._fill()

    def set_groups(self, groups: object) -> None:
        """Set the group number of each row of the whole file (a buffer of `uint32`)."""
        ids = [*cast("list[int]", groups)]
        if any(g < 0 for g in ids):
            message = "a group number is not negative"
            raise ValueError(message)
        self._ids = (ct.c_uint32 * max(len(ids), 1))(*ids)
        self._nids = len(ids)
        count = max(ids, default=-1) + 1
        if self._summaries is None:
            self._ngroups = count
            self._summaries = (_Summary * max(count, 1))()
            for item in self._summaries:
                _init(item)
        elif count > self._ngroups:
            message = "a group number is beyond the groups of this statistics object"
            raise ValueError(message)
        if hasattr(self, "struct"):
            self._fill()

    def _fill(self) -> None:
        s = self.struct
        fields: dict[str, object] = {"size": ct.sizeof(_Stats), "limit_count": self._nlimits}
        if self._summary is not None:
            fields["summary"] = ct.pointer(self._summary)
        if self._nlimits:
            fields["limits"] = ct.cast(self._limits, ct.POINTER(_Limit))
        if self._edges is not None:
            fields["hist_counts"] = ct.cast(self._counts, ct.POINTER(ct.c_uint64))
            fields["hist_bins"] = self._edges[2]
            fields["hist_low"], fields["hist_high"] = self._edges[0], self._edges[1]
        if self._ids is not None and self._summaries is not None:
            fields["group_ids"] = ct.cast(self._ids, ct.POINTER(ct.c_uint32))
            fields["group_id_count"] = self._nids
            fields["groups"] = ct.cast(self._summaries, ct.POINTER(_Summary))
            fields["group_count"] = self._ngroups
        for name, value in fields.items():
            setattr(s, name, value)

    @property
    def summary(self) -> SummaryView | None:
        """The summary of all rows, or `None` when it was not asked for."""
        return None if self._summary is None else _view(self._summary)

    @property
    def limits(self) -> list[tuple[float, int, int]]:
        """For each limit: `(limit, rows below, rows at the limit or above)`."""
        return [(x.limit, x.below, x.at_or_above) for x in self._limits[: self._nlimits]]

    @property
    def histogram(self) -> tuple[list[int], int, int] | None:
        """`(bin counts, rows below the lower edge, rows at the upper edge or above)`."""
        if self._edges is None:
            return None
        return list(self._counts), self.struct.hist_below, self.struct.hist_above

    @property
    def groups(self) -> list[SummaryView]:
        """The summary of each group, in group-number order."""
        if self._summaries is None:
            return []
        return [_view(g) for g in self._summaries[: self._ngroups]]

    def merge(self, other: "ColumnStatistics") -> None:
        """Join the statistics of `other` into this object. Raises `ValueError` if they differ."""
        code = _library().rm_unitsglue_stats_merge(ct.byref(self.struct), ct.byref(other.struct))
        if code != 0:
            raise ValueError(_BAD.get(code, "statistics cannot be merged"))


def make_statistics(
    n_out: int,
    options: dict[str, object],
) -> tuple[ColumnStatistics, ...]:
    """Make one statistics object for each result column from the keyword options."""
    return tuple(
        ColumnStatistics(
            summary=bool(options["summary"]),
            limits=options["limits"],
            histogram=options["histogram"],
            groups=options["groups"],
        )
        for _ in range(n_out)
    )


def run_with_statistics(
    shape: tuple[int, int, int],
    columns: tuple[
        list[tuple[ct.Array[Any], int, bool]],
        list[tuple[ct.Array[Any], int, bool]] | None,
        tuple[ct.Array[Any], int, bool] | None,
    ],
    window: tuple[int, int],
    stats: tuple[ColumnStatistics, ...],
) -> None:
    """Call `rm_unitsglue_call_batch_stats` once (the lock is released by ctypes)."""
    identifier, n_in, n_out = shape
    inputs, outputs, status = columns
    rows, first_row = window
    lib = _library()
    in_ptrs = (ct.c_void_p * max(n_in, 1))(*(ct.addressof(a) for a, _, _ in inputs))
    in_lens = (ct.c_size_t * max(n_in, 1))(*(n for _, n, _ in inputs))
    out_ptrs = (ct.c_void_p * max(n_out, 1))(
        *(ct.addressof(a) for a, _, _ in outputs) if outputs else ()
    )
    stat_ptrs = (ct.c_void_p * max(n_out, 1))(*(ct.addressof(s.struct) for s in stats))
    code = lib.rm_unitsglue_call_batch_stats(
        identifier,
        rows,
        first_row,
        in_ptrs,
        in_lens,
        out_ptrs if outputs else None,
        ct.addressof(status[0]) if status else None,
        stat_ptrs,
    )
    if code != 0:
        errors = getattr(importlib.import_module("._bulk", __package__), "_CALL_ERRORS")
        raise ValueError(_BAD.get(code) or errors.get(code, "bulk call failed"))
