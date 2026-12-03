"""Write Rust literals for the generated tables (`src/generated/`).

Provide exact rationals, float bit patterns and unit constants for
tools/oracle/gen_fixtures.py and tools/glue/gen_signatures.py.

The stored f64 value of a unit follows the method of the crate (spec/algebra.yaml,
`factor_value`): the factor rounded to nearest, times pi**pi rounded to nearest, rounded once more
(only when pi is not 0).
"""

from __future__ import annotations

import struct
from fractions import Fraction as Fr

import formulas as fo
import mpmath

mpmath.mp.dps = 80
PI_RANGE = range(-8, 9)


def group(n: int) -> str:
    """Return a decimal integer literal with `_` every three digits (clippy unreadable_literal)."""
    sign = "-" if n < 0 else ""
    s = str(abs(n))
    if len(s) <= 5:
        return sign + s
    parts = []
    while s:
        parts.append(s[-3:])
        s = s[:-3]
    return sign + "_".join(reversed(parts))


def rat(f: Fr) -> str:
    """`Rational::raw(n, d)` of a reduced fraction."""
    return f"Rational::raw({group(f.numerator)}, {group(f.denominator)})"


def pi_power(k: int, fmt: str) -> Fr:
    """pi**k correctly rounded in the format (route O: 80 digits, then exact rounding)."""
    v = mpmath.pi ** k
    m, e = mpmath.frexp(v)
    exact = Fr(int(mpmath.floor(m * 2**120))) * Fr(2) ** (e - 120)
    r = fo.round_normal(exact, fmt)
    if r is None:
        raise ValueError(k)
    return r


def stored_value(u: fo.U, fmt: str = "f64") -> Fr | None:
    """Return the factor value by the crate's method, or None for a number that is not normal."""
    r = fo.round_normal(u.factor, fmt)
    if r is None:
        return None
    if u.pi == 0:
        return r
    if u.pi not in PI_RANGE:
        return None
    return fo.round_normal(r * pi_power(u.pi, fmt), fmt)


def f64_bits(v: Fr) -> str:
    """`f64::from_bits(0x...)` of an exact f64 value."""
    h = struct.unpack("<Q", struct.pack("<d", float(v)))[0]
    s = f"{h:016x}"
    return f"f64::from_bits(0x{s[0:4]}_{s[4:8]}_{s[8:12]}_{s[12:16]})"


def f32_bits(v: Fr) -> str:
    """`f32::from_bits(0x...)` of an exact f32 value."""
    h = struct.unpack("<I", struct.pack("<f", float(v)))[0]
    s = f"{h:08x}"
    return f"f32::from_bits(0x{s[0:4]}_{s[4:8]})"


def unit(u: fo.U) -> str:
    """`Unit::from_parts(...)` of an oracle unit."""
    d = ", ".join(str(e) for e in u.dim)
    v = stored_value(u)
    if v is None:
        raise ValueError(u)
    return (
        f"Unit::from_parts(Dimension::new({d}), {rat(u.factor)}, {u.pi}, {rat(u.offset)}, "
        f"{f64_bits(v)})"
    )


def pi_tables() -> str:
    """Return the const tables of pi**k, k = -8..=8, for f64 and f32."""
    f64s = ",\n    ".join(f64_bits(pi_power(k, "f64")) for k in PI_RANGE)
    f32s = ",\n    ".join(f32_bits(pi_power(k, "f32")) for k in PI_RANGE)
    return (
        "/// `pi^k` rounded to nearest `f64`, for `k = -8..=8` (index `k + 8`).\n"
        f"pub const PI_POWERS_F64: [f64; 17] = [\n    {f64s},\n];\n\n"
        "/// `pi^k` rounded to nearest `f32`, for `k = -8..=8` (index `k + 8`).\n"
        f"pub const PI_POWERS_F32: [f32; 17] = [\n    {f32s},\n];\n"
    )
