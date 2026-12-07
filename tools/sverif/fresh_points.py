"""Fresh oracle points for SVERIF (fixture generator, like tools/oracle/).

Route O: Python Fraction (formulas.py) and mpmath at 60 digits. Route X uses the
pinned scipy.constants oracle adapter; no package source is read.
The inputs are not in tests/fixtures/ (checked after rounding to each float type).
"""

from __future__ import annotations

import argparse
import datetime as dt
import importlib
import pathlib
import struct
import sys
from fractions import Fraction as Fr

mpmath = importlib.import_module("mpmath")

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
fo = importlib.import_module("formulas")
gx = importlib.import_module("gen_fixtures")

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
    value = mpmath.mpf(x.numerator) / x.denominator
    origin = mpmath.mpf(zero.numerator) / zero.denominator
    y = (value - origin) * k
    scale = (abs(value) + abs(origin)) * abs(k)
    return float(y), float(scale)


def exact_points() -> list[str]:
    """Build fresh exact rows from definitions and retained signature input, never Rust."""
    existing = {
        tuple(line.split("\t")[:2])
        for line in (ROOT / "tests/fixtures/exact.tsv").read_text().splitlines()
        if not line.startswith("#")
    }
    rows: list[str] = []

    def add(function: str, args: str, expected: str, x: float | None = None) -> None:
        if (function, args) in existing:
            message = f"not fresh: {function} {args}"
            raise ValueError(message)
        upstream = "-" if x is None else repr(x)
        rows.append(f"exact:{function}\t-\t{args}\t-\t{expected}\t-\t-\t{upstream}")

    for symbol in ("daA", "cPa", "µs", "nmol", "kcd", "rHz", "qV"):
        if ("find_unit", symbol) not in existing:
            add("find_unit", symbol, fo.find_unit(symbol).text(), gx.x_symbol(symbol))
    # Prefix fixtures cover every valid symbol: fresh adverse symbols give exact typed errors.
    for symbol in ("DA", "micro", "µµ"):
        try:
            fo.find_prefix(symbol)
        except fo.OracleError as error:
            add("find_prefix", symbol, error.code)
    for dims in ((2, -3, 4, -5, 6, -7, 8), (0, 9, -8, 0, 7, 0, -6), (-3, 0, 2, 0, -1, 4, 0)):
        add("format_base", ",".join(map(str, (*dims, 128))), fo.format_base(dims))
    for spec in ("Pa m^3", "N m^-2", "J s^-1 m^0"):
        expected = fo.symbol_of(gx.spec_unit(spec))
        add("symbol_of", spec, expected)
    for text in (" (ft / s)^2 ", "µs / (ms)", "Pa * (cm)^3"):
        add("parse_unit", text, fo.parse_unit(text).text(), gx.x_text(text))
    rows.extend(signature_points(existing))
    return rows


def signature_points(existing: set[tuple[str, ...]]) -> list[str]:
    """Derive independent exact expectations from the retained extracted spec rows."""
    rows: list[str] = []

    def add(function: str, args: str, expected: str) -> None:
        if (function, args) in existing:
            message = f"not fresh: {function} {args}"
            raise ValueError(message)
        if sum(row.startswith(f"exact:{function}\t") for row in rows) < 3:
            rows.append(f"exact:{function}\t-\t{args}\t-\t{expected}\t-\t-\t-")

    source = (ROOT / "tools/glue/signatures.tsv").read_text().splitlines()
    records = [line.split("\t") for line in source if not line.startswith("#")][1:]
    triples: dict[tuple[str, str, str], list[list[str]]] = {}
    for record in records:
        triples.setdefault(tuple(record[:3]), []).append(record)
    for key, run in sorted(triples.items()):
        args = ",".join(key)
        if ("arguments", args) not in existing:
            add("arguments", args, f"{len(run)}|" + ",".join(f"{r[5]}:{r[3]}" for r in run))
    temperatures: set[str] = set()
    for record in records:
        args = ",".join([*record[:3], record[5]])
        if ("find_argument", args) not in existing:
            expected = f"{record[3]}|{record[6]}|{record[7]}|{fo.parse_unit(record[7]).text()}"
            add("find_argument", args, expected)
        if record[7] in ("K", "degC", "degF", "degR") and record[7] not in temperatures:
            temperatures.add(record[7])
            ratio, pi, zero = fo.conversion(fo.find_unit("dK"), fo.parse_unit(record[7]))
            add("check_argument", args + ",d|K", gx.CONVERSION_TEXT.format(ratio, pi, zero))
    return rows


def main() -> int:
    """Write the table."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    ap.add_argument("--out", default=str(ROOT / "tests/sverif/generated/fresh_points.tsv"))
    args = ap.parse_args()
    upstream = gx.scipy.__version__
    if (mpmath.__version__, gx.np.__version__, upstream) != ("1.4.1", "2.5.5", "1.18.1"):
        message = "fresh oracle requires pinned mpmath/numpy/scipy versions"
        raise ValueError(message)
    fx = {"a": fixture_keys("values.tsv", "a"), "b": fixture_keys("values_f32.tsv", "b")}
    head = (
        f"# generator: tools/sverif/fresh_points.py {dt.datetime.now(dt.UTC).date().isoformat()} "
        f"python {sys.version.split()[0]} mpmath {mpmath.__version__} "
        f"numpy {gx.np.__version__} scipy {upstream}; O exact Fraction/60 digits; "
        "X scipy.constants; exact: rows carry text O in column o"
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
            x = gx.x_convert(a, b, vt, text=True)
            rows.append(f"{name}\t{vt!r}\t{a}\t{b}\t{o:.17g}\t{scale:.17g}\t{k}\t{x}")
    for sym in ("ft^2", "mi^-1", "lb^2", "atm^2"):
        u = fo.parse_unit(sym)
        o = float(mpmath.mpf(u.factor.numerator) / u.factor.denominator * mpmath.pi**u.pi)
        x = gx.x_text(sym)
        k = 2 if u.pi else 0.5
        rows.append(f"factor_value\t-\t{sym}\t-\t{o:.17g}\t{abs(o):.17g}\t{k}\t{x}")
    rows.extend(exact_points())
    out = pathlib.Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(rows) + "\n")
    return 0


if __name__ == "__main__":
    with mpmath.workdps(60):
        sys.exit(main())
