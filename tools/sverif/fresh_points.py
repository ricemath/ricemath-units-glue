"""Fresh oracle points for SVERIF (fixture generator, like tools/oracle/).

Route O only: Python Fraction (formulas.py) and mpmath at 60 digits. Route X (upstream) is
used only with `--upstream-src PATH` when scipy imports; otherwise the column is `-`.
The inputs are not in tests/fixtures/ (checked after rounding to each float type).
"""

from __future__ import annotations

import argparse
import datetime
import importlib
import pathlib
import struct
import sys
from fractions import Fraction as Fr

mpmath = importlib.import_module("mpmath")

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
fo = importlib.import_module("formulas")

# (value, from, to, types): main range, near the range ends, each side of a zero point.
DRAWS = [
    (7.3, "m", "ft", "ab"),
    (-183.77, "ft", "m", "ab"),
    (41.9, "psi", "Pa", "ab"),
    (1e-30, "m", "ft", "ab"),
    (1e-305, "m", "ft", "a"),
    (2.5e306, "m", "ft", "a"),
    (3.2e37, "m", "ft", "b"),
    (32.25, "degF", "K", "ab"),
    (31.75, "degF", "K", "ab"),
    (-40.5, "degF", "degC", "ab"),
]


def to_f32(v: float) -> float:
    """Round a float to f32 (IEEE nearest even) and return it as a float."""
    return struct.unpack("<f", struct.pack("<f", v))[0]


def fixture_keys(name: str, t: str) -> set[tuple[float, str]]:
    """Return the (value, units) keys of the convert rows of a fixture file, rounded to `t`."""
    keys: set[tuple[float, str]] = set()
    path = ROOT / "tests" / "fixtures" / name
    for line in path.read_text().splitlines():
        f = line.split("\t")
        if line.startswith("#") or len(f) != 8 or f[0] != "convert" or f[1] == "-":
            continue
        v = float(f[1])
        keys.add((to_f32(v) if t == "b" else v, f[2]))
    return keys


def oracle(v: float, a: str, b: str) -> tuple[float, float]:
    """Return the exact result and the bound scale of convert(v, a, b), as floats."""
    ratio, pi, zero = fo.conversion(fo.u_of(a), fo.u_of(b))
    x = Fr(v)
    k = mpmath.mpf(ratio.numerator) / ratio.denominator * mpmath.pi**pi
    y = (mpmath.mpf(x.numerator) / x.denominator - mpmath.mpf(zero.numerator) / zero.denominator) * k
    scale = (abs(mpmath.mpf(x.numerator) / x.denominator) + abs(mpmath.mpf(zero.numerator) / zero.denominator)) * abs(k)
    return float(y), float(scale)


def main() -> int:
    """Write the table."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    args = ap.parse_args()
    upstream = "none"
    if args.upstream_src is not None:
        try:
            upstream = importlib.import_module("scipy").__version__
        except ImportError:
            sys.stderr.write("SKIPPED: scipy is not installed; upstream column is -\n")
    fx = {"a": fixture_keys("values.tsv", "a"), "b": fixture_keys("values_f32.tsv", "b")}
    head = (
        f"# generator: tools/sverif/fresh_points.py {datetime.date.today().isoformat()} "
        f"mpmath {mpmath.__version__} upstream {upstream}"
    )
    rows = [head, "# function\tvalue\tfrom\tto\to\tscale\tk\tupstream"]
    for v, a, b, types in DRAWS:
        _, pi, _ = fo.conversion(fo.u_of(a), fo.u_of(b))
        for t in types:
            vt = to_f32(v) if t == "b" else v
            if (vt, f"{a},{b}") in fx[t]:
                continue
            o, scale = oracle(vt, a, b)
            name = "convert_f32" if t == "b" else "convert"
            k = 8 if pi != 0 else 4
            rows.append(f"{name}\t{vt!r}\t{a}\t{b}\t{o:.17g}\t{scale:.17g}\t{k}\t-")
    for sym in ("ft^2", "mi^-1", "lb^2", "atm^2"):
        u = fo.parse_unit(sym)
        o = float(mpmath.mpf(u.factor.numerator) / u.factor.denominator * mpmath.pi**u.pi)
        rows.append(f"factor_value\t-\t{sym}\t-\t{o:.17g}\t{abs(o):.17g}\t{2 if u.pi else 0.5}\t-")
    out = pathlib.Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(rows) + "\n")
    return 0


if __name__ == "__main__":
    with mpmath.workdps(60):
        sys.exit(main())
