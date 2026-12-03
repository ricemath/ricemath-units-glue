"""Write the generated unit table, fixture files and MANIFEST.

Generate the outputs of ricemath-units-glue from the exact definitions.

Run from the repository root, after tools/glue/gen_signatures.py:
    nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Route O: the exact definitions and the exact algebra of formulas.py (Python Fraction); the
generator stops when route S (a second chain of units for every table unit; mpmath at the
precision of the type for every rounding) differs. Route X: scipy.constants (BSD-3-Clause),
called for values only: the factors of the units, an expression evaluated by Python with those
factors, and scipy.constants.convert_temperature. A float mirror (numpy scalars) of the stated
method checks that each bound holds with room.
"""

from __future__ import annotations

import argparse
import ast
import hashlib
import math
import operator
import pathlib
import re
import sys
from typing import TYPE_CHECKING
from fractions import Fraction as Fr

import mpmath
import numpy as np
import scipy
from scipy import constants as sc

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import formulas as fo
import rustgen as rg

if TYPE_CHECKING:
    from collections.abc import Callable

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
TYPES = {"f64": (np.float64, 2.0**-52, 2.0**-1022), "f32": (np.float32, 2.0**-23, 2.0**-126)}
mpmath.mp.dps = 60

# ---------------------------------------------------------------------------------------------
# Fixture unit specs: items "[prefix|]symbol[^int]" joined by one space
# ---------------------------------------------------------------------------------------------


def spec_unit(spec: str) -> fo.U:
    """Decode a fixture spec with the oracle algebra (as in tests/common)."""
    items = spec.split(" ")
    if spec == "1":
        return fo.ONE
    if len(items) == 1 and "|" not in spec and "^" not in spec:
        return fo.u_of(spec)
    out = fo.ONE
    for item in items:
        m = re.fullmatch(r"(?:([^|]+)\|)?([A-Za-z_]+)(?:\^(-?\d+))?", item)
        if m is None:
            raise ValueError(spec)
        base = fo.u_of(m.group(2))
        if m.group(1):
            base = fo.product(fo.U(fo.dim(), Fr(10) ** fo.PREFIX_BY[m.group(1)][2]), base)
        out = fo.product(out, fo.power(base, int(m.group(3) or 1)))
    return out


# ---------------------------------------------------------------------------------------------
# Route X: scipy.constants
# ---------------------------------------------------------------------------------------------

R_K = sc.convert_temperature(1.0, "Rankine", "Kelvin")
X_FACTOR = {
    "g": sc.gram, "L": sc.liter, "l": sc.liter, "bar": sc.bar, "min": sc.minute, "h": sc.hour,
    "d": sc.day, "deg": sc.degree, "in": sc.inch, "ft": sc.foot, "mi": sc.mile, "lb": sc.pound,
    "lbm": sc.pound, "lbf": sc.lbf, "psi": sc.psi, "atm": sc.atm, "torr": sc.torr,
    "Torr": sc.torr, "BTU_IT": sc.Btu_IT, "Btu": sc.Btu_IT, "cal_IT": sc.calorie_IT,
    "kWh": sc.kilo * sc.hour, "hp": sc.hp, "gal": sc.gallon, "degR": R_K, "delta_degF": R_K,
    "degF": R_K,
}
X_PREFIX = {
    "Q": sc.quetta, "R": sc.ronna, "Y": sc.yotta, "Z": sc.zetta, "E": sc.exa, "P": sc.peta,
    "T": sc.tera, "G": sc.giga, "M": sc.mega, "k": sc.kilo, "h": sc.hecto, "da": sc.deka,
    "d": sc.deci, "c": sc.centi, "m": sc.milli, "u": sc.micro, "µ": sc.micro, "n": sc.nano,
    "p": sc.pico, "f": sc.femto, "a": sc.atto, "z": sc.zepto, "y": sc.yocto, "r": sc.ronto,
    "q": sc.quecto,
}
X_NONE = {"mmHg"}  # scipy.constants.mmHg is the torr; the conventional mmHg differs by 1.4e-7
X_TEMP = {"K": "Kelvin", "degC": "Celsius", "degF": "Fahrenheit", "degR": "Rankine"}


def x_symbol(sym: str) -> float | None:
    """Return the scipy factor of a symbol (with a prefix), or None."""
    if sym in fo.BY_SYMBOL:
        if sym in X_NONE:
            return None
        return float(X_FACTOR.get(sym, 1.0))
    for plen in (2, 1):
        head, rest = sym[:plen], sym[plen:]
        if head in X_PREFIX and rest in fo.BY_SYMBOL and rest not in X_NONE:
            return float(X_PREFIX[head]) * float(X_FACTOR.get(rest, 1.0))
    return None


X_BINARY = {ast.Add: operator.add, ast.Sub: operator.sub, ast.Mult: operator.mul,
            ast.Div: operator.truediv, ast.Pow: operator.pow}
X_UNARY = {ast.UAdd: operator.pos, ast.USub: operator.neg}


def x_expression(node: ast.expr, env: dict[str, float]) -> int | float:
    """Evaluate numeric route X expressions without executing Python code.

    Preserve Python's expression tree and numeric types so each arithmetic operation
    has the same operands and order as the former expression evaluation.
    """
    if isinstance(node, ast.Constant) and type(node.value) in (int, float):
        return node.value
    if isinstance(node, ast.Name):
        return env[node.id]
    if isinstance(node, ast.BinOp) and type(node.op) in X_BINARY:
        return X_BINARY[type(node.op)](x_expression(node.left, env),
                                      x_expression(node.right, env))
    if isinstance(node, ast.UnaryOp) and type(node.op) in X_UNARY:
        return X_UNARY[type(node.op)](x_expression(node.operand, env))
    message = "unsupported route X expression"
    raise ValueError(message)


def x_text(text: str) -> float | None:
    """Route X of a unit text: Python evaluates the expression with the scipy factors."""
    names = {}
    for sym in set(re.findall(r"[A-Za-z_µ]+", text)):
        v = x_symbol(sym)
        if v is None:
            return None
        names[f"v{len(names)}"] = (sym, v)
    expr = text
    for key, (sym, _) in sorted(names.items(), key=lambda kv: -len(kv[1][0])):
        expr = re.sub(rf"(?<![A-Za-z_µ]){re.escape(sym)}(?![A-Za-z_µ])", key, expr)
    expr = re.sub(r"(?<![0-9.])0+(\d)", r"\1", expr.replace("^", "**"))
    env = {k: v for k, (_, v) in names.items()}
    return float(x_expression(ast.parse(expr, mode="eval").body, env))


def x_spec(spec: str) -> float | None:
    """Route X of a fixture spec: the spec as unit text, then x_text."""
    parts = []
    for item in spec.split(" "):
        m = re.fullmatch(r"(?:([^|]+)\|)?([A-Za-z_]+)(?:\^(-?\d+))?", item)
        if m is None:
            return None
        sym = (m.group(1) or "") + m.group(2)
        parts.append(f"{sym}^({m.group(3)})" if m.group(3) else sym)
    return x_text("*".join(parts))


# ---------------------------------------------------------------------------------------------
# Small helpers
# ---------------------------------------------------------------------------------------------


def rtext(f: Fr) -> str:
    """Format a rational as `n/d`."""
    return f"{f.numerator}/{f.denominator}"


def ftext(v: float) -> str:
    """Format a float with the shortest round trip."""
    if math.isnan(v):
        return "NaN"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(float(v))


def exact_pi(k: int) -> mpmath.mpf:
    """pi**k at the working precision."""
    return mpmath.pi**k


def to_type(v: float, t: str) -> float:
    """Return the value of type t nearest to v (as a Python float)."""
    with np.errstate(all="ignore"):
        return float(TYPES[t][0](v))


def check_round_s(f: Fr, fmt: str) -> None:
    """Route S of a rounding: mpmath at the precision of the format agrees with route O."""
    o = fo.round_normal(f, fmt)
    p = fo.FORMATS[fmt][0]
    raw = mpmath.libmp.from_rational(f.numerator, f.denominator, p, "n")
    s = mpmath.mpf(raw)
    s_fr = Fr(int(s.man)) * Fr(2) ** int(s.exp) if s != 0 else Fr(0)
    if o is not None and o != s_fr:
        message = f"rounding route S differs: {f} {fmt}"
        raise SystemExit(message)


# ---------------------------------------------------------------------------------------------
# The generated unit table
# ---------------------------------------------------------------------------------------------

KIND = {"si-base": "Kind::SiBase", "si-derived": "Kind::SiDerived",
        "si-accepted": "Kind::SiAccepted", "customary": "Kind::Customary",
        "temperature": "Kind::Temperature"}


def units_rs() -> str:
    """Build the text of src/generated/units.rs."""
    s = fo.route_s()
    for e in fo.TABLE:
        if s[e.symbol] != e.o:
            message = f"route S differs for {e.symbol}: {s[e.symbol]} != {e.o}"
            raise SystemExit(message)
        check_round_s(e.o.factor, "f64")
        check_round_s(e.o.factor, "f32")
    for k in rg.PI_RANGE:
        for fmt in ("f64", "f32"):
            hi = mpmath.pi**k
            with mpmath.workprec(fo.FORMATS[fmt][0]):
                conv = +hi  # one correctly rounded conversion of the 60-digit value
            got = Fr(int(conv.man)) * Fr(2) ** int(conv.exp)
            if got != rg.pi_power(k, fmt):
                message = f"pi^{k} route S differs ({fmt})"
                raise SystemExit(message)
    rows = []
    for e in fo.TABLE:
        rows.append(
            f"    UnitDef {{ symbol: {q(e.symbol)}, name: {q(e.name)}, kind: {KIND[e.kind]}, "
            f"prefixable: {str(e.prefixable).lower()}, unit: {rg.unit(e.o)} }},"
        )
    prefixes = [f"    Prefix {{ symbol: {q(p[0])}, name: {q(p[1])}, exponent: {p[2]} }},"
                for p in fo.PREFIXES]
    return (
        "//! The unit table, the prefix table and the powers of pi: generated by\n"
        f"//! `tools/oracle/gen_fixtures.py` {VERSION} from `tools/oracle/formulas.py`. "
        "Do not edit.\n//!\n"
        "//! Each factor is exact (route O, the stated definition) and equal to a second chain "
        "of\n//! units (route S); the `f64` value follows the method of "
        "`crate::algebra::factor_value`.\n\n"
        "use crate::dimension::Dimension;\nuse crate::rational::Rational;\n"
        "use crate::table::{Kind, Prefix, UnitDef};\nuse crate::unit::Unit;\n\n"
        f"/// The unit table ({len(fo.TABLE)} rows, symbols unique; aliases are rows of their "
        "own).\n#[rustfmt::skip]\n"
        f"pub static UNITS: [UnitDef; {len(fo.TABLE)}] = [\n" + "\n".join(rows) + "\n];\n\n"
        f"/// The SI prefixes ({len(fo.PREFIXES)} rows; micro as `u` and as `µ`).\n"
        "#[rustfmt::skip]\n"
        f"pub static PREFIXES: [Prefix; {len(fo.PREFIXES)}] = [\n" + "\n".join(prefixes)
        + "\n];\n\n" + rg.pi_tables()
    )


def q(s: str) -> str:
    """Quote a Rust string literal (the texts here are plain)."""
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


# ---------------------------------------------------------------------------------------------
# Exact rows
# ---------------------------------------------------------------------------------------------


def exact_row(function: str, args: str, f: Callable[[], str], x: str = "-") -> str:
    """One row of exact.tsv: the oracle value text or its error code."""
    try:
        value = f()
    except fo.OracleError as e:
        return f"{function}\t{args}\t{e.code}\t-\t-"
    return f"{function}\t{args}\t-\t{value}\t{x}"


def unit_x(u_text_x: float | None) -> str:
    """Format the x column of a unit result."""
    return "-" if u_text_x is None else ftext(u_text_x)


PAIRS = [
    ("lbf", "in^-2"), ("kg", "m s^-2"), ("N", "m"), ("W", "s"), ("J", "s^-1"),
    ("BTU_IT", "h^-1 ft^-2 delta_degF^-1"), ("k|m", "h^-1"), ("deg", "deg"), ("deg^3", "deg"),
    ("deg^3", "deg^2"), ("Q|m", "Y|m"), ("q|m", "y|m"), ("degC", "m"), ("m", "degF"),
    ("m^2147483647", "m"), ("gal", "min^-1"), ("lb", "ft^-3"), ("ohm", "S"), ("V", "A"),
    ("Wb", "m^-2"), ("cd", "sr"), ("mol", "s^-1"), ("Pa", "s"), ("rad", "m"),
]


def algebra_rows() -> list[str]:
    """Rows of product, quotient, power, root and conversion (the seed module)."""
    out = []
    for a, b in PAIRS:
        for name, op in (("product", fo.product), ("quotient", fo.quotient)):
            def f(a: str = a, b: str = b, op: Callable[[fo.U, fo.U], fo.U] = op) -> str:
                return op(spec_unit(a), spec_unit(b)).text()
            xa, xb = x_spec(a), x_spec(b)
            x = None
            if xa is not None and xb is not None:
                x = xa * xb if name == "product" else xa / xb
            out.append(exact_row(name, f"{a},{b}", f, unit_x(x)))
    powers = [("in", -2), ("ft", 3), ("deg", 4), ("deg", 5), ("deg", -4), ("m", 0), ("Q|m", 2),
              ("Q|m", 1), ("degF", 2), ("degC", 1), ("mi", -1), ("L", -3), ("g", 12), ("g", 13),
              ("m^1000000000", 3), ("psi", 2), ("BTU_IT", -1), ("k|W h", 1), ("u|s", -2),
              ("lbf", 7), ("lbf", 8)]
    for s, k in powers:
        xs = x_spec(s)
        x = None if xs is None else xs**k
        out.append(exact_row("power", f"{s},{k}", lambda s=s, k=k: fo.power(spec_unit(s),
                                                                              k).text(),
                             unit_x(x)))
    roots = [("m^2", 2), ("ft^2", 2), ("ft", 2), ("in^3", 3), ("L", 3), ("m", 0), ("m", -1),
             ("degC", 2), ("deg^2", 2), ("deg", 2), ("gal", 3), ("m^-4", 4), ("k|m^2", 2),
             ("psi^2", 2), ("m", 1), ("h^2", 2), ("c|m^6", 3), ("k|g^2 m^-6", 2)]
    for s, n in roots:
        xs = x_spec(s)
        x = None if xs is None or n < 1 else xs ** (1.0 / n)
        out.append(exact_row("root", f"{s},{n}", lambda s=s, n=n: fo.root(spec_unit(s),
                                                                           n).text(),
                             unit_x(x)))
    conv = [("degF", "degC"), ("degC", "degF"), ("K", "degC"), ("degC", "K"), ("degF", "K"),
            ("K", "degF"), ("degR", "degF"), ("degF", "degR"), ("atm", "torr"), ("psi", "k|Pa"),
            ("deg", "rad"), ("rad", "deg"), ("m", "s"), ("degC", "delta_degC"),
            ("degC", "K deg"), ("Q|m", "q|m"), ("mi", "ft"), ("BTU_IT", "cal_IT"),
            ("kWh", "BTU_IT"), ("hp", "W"), ("gal", "in^3"), ("deg^2", "sr"), ("degC", "degC")]
    for a, b in conv:
        def f(a: str = a, b: str = b) -> str:
            r, pi, z = fo.conversion(spec_unit(a), spec_unit(b))
            return f"{rtext(r)};{pi};{rtext(z)}"
        out.append(exact_row("conversion", f"{a},{b}", f))
    return out


FIND = [
    *[e.symbol for e in fo.TABLE],
    "km", "mm", "um", "µm", "nm", "dam", "hPa", "kPa", "MPa", "GPa", "mg", "Mg", "ms", "us",
    "µs", "kJ", "MJ", "kW", "MW", "mL", "ml", "dL", "mbar", "kbar", "mA", "kV", "mmol",
    "kmol", "Qm", "qm", "Ys", "ys", "mcd", "PPa", "PA", "mkat", "mGy", "Ts", "kHz", "MHz", "GHz",
    "mrad", "msr", "nF", "pF", "uH", "mT", "kN", "kohm", "Mohm", "mS", "mWb", "klm", "klx",
    "kBq", "mSv", "kK", "mK", "cg", "dg", "dag", "hg", "kat", "dPa", "das",
    "kft", "mkg", "kkg", "kdegC", "mdegF", "kmin", "kh", "kd", "mdeg", "kBtu", "MWh", "kpsi",
    "matm", "kin", "kdelta_degC", "xyz", "", "Km", "mmm", "µ", "da", "d_", "kilometre",
    "M", "KM", "Kg", "s_", "deg_", "BTU", "btu", "Degc", "kL_", "uµm",
]


def lookup_rows() -> list[str]:
    """Rows of find_unit and find_prefix."""
    out = []
    for s in FIND:
        out.append(exact_row("find_unit", s, lambda s=s: fo.find_unit(s).text(),
                             unit_x(x_symbol(s))))
    for s in [p[0] for p in fo.PREFIXES] + ["K", "mm", "", "deka", "D", "U"]:
        def f(s: str = s) -> str:
            p = fo.find_prefix(s)
            return f"{p[0]}|{p[1]}|{p[2]}"
        out.append(exact_row("find_prefix", s, f))
    return out


PARSE = [
    "kg*m/s^2", "W/(m^2*K)", "lbf/in^2", "BTU_IT/(h*ft^2*degF)", "BTU_IT/(h*ft^2*delta_degF)",
    "degC", " degC ", "degF", "(degC)", "degC^1", "degC*m", "m*degC", "K", "degR", "delta_degC",
    "kg * m / s ^ 2", "  kg*m/s^2  ", "m/s*s", "m/(s*s)", "m/s/s", "1", "1/s", "1^2", "(1)",
    "m^-2", "m^+2", "m^ -2", "m ^2", "m^(2)", "m^- 2", "m^99", "m^100", "m^-99", "m^-100",
    "m^007", "m^2^3", "m2", "m^", "m^-", "", "   ", "*", "m*", "m/", "*m", "(m", "m)", "()",
    "((((((((m))))))))", "(((((((((m)))))))))", "((((((((m)))))))) ", "m m", "m**2", "m·s",
    "m;s", "km/h", "mi/h", "ft/s^2", "gal/min", "L/s", "kWh", "k|m", "kft", "mkg", "xyz*m",
    "m*xyz", "m/(xyz)", "Qm^5", "Qm*Qm", "deg^4", "deg^5", "deg*deg*deg*deg*deg", "(deg^2)^2",
    "(deg^3)^2", "psi*in^2", "lbf/ft^2*ft^2", "µm", "um", "J/(kg*K)", "Btu/lb", "ft^3/lb",
    "lb/ft^3", "kg/kg", "lb/lb", "m^3/kg", "W/(m*K)", "BTU_IT/(h*ft*delta_degF)",
    "kat/mol", "cd*sr", "lm/m^2", "V*A", "ohm*A^2", "Wb/m^2", "H/ohm", "F*V", "C/s",
    "mmHg", "torr/atm", "cal_IT/(g*delta_degC)", "hp/W", "rad/deg", "1/1", "m/1", "1*1",
    "(m^2)^2", "((m/s)^2/(kg^-1))", "s^-1*Hz^-1", "N*m/J", "x^2", "_", "dam", "mµ",
]


def parse_rows() -> list[str]:
    """Rows of parse_unit."""
    out = []
    for t in PARSE:
        x = None
        try:
            fo.parse_unit(t)
            x = x_text(t)
        except fo.OracleError:
            x = None
        out.append(exact_row("parse_unit", t, lambda t=t: fo.parse_unit(t).text(), unit_x(x)))
    return out


def format_rows() -> list[str]:
    """Rows of format_base and symbol_of."""
    out = []
    dims = [(0,) * 7, (1, 1, -2, 0, 0, 0, 0), (1, -1, -2, 0, 0, 0, 0), (1, 2, -3, -1, 0, 0, 0),
            (-1, -2, 4, 2, 0, 0, 0), (0, 0, 0, 0, 1, 0, 0), (0, 0, 0, 0, 0, 1, 0),
            (0, 0, 0, 0, 0, 0, 1), (0, 1, 0, 0, 0, 0, 0), (0, -1, 0, 0, 0, 0, 0),
            (2**31 - 1, -(2**31), 0, 0, 0, 0, 0), (1, 1, 1, 1, 1, 1, 1), (-1,) * 7,
            (0, 0, -1, 0, 0, 1, 0), (1, 0, -3, 0, -1, 0, 0)]
    for d in dims:
        text = fo.format_base(d)
        n = len(text.encode())
        for buf in (n, n + 5, n - 1, 0):
            args = ",".join(str(e) for e in d) + f",{buf}"
            def f(text: str = text, n: int = n, buf: int = buf) -> str:
                if buf < n:
                    message = "InvalidInput:buf"
                    raise fo.OracleError(message)
                return text
            out.append(exact_row("format_base", args, f))
    specs = [e.symbol for e in fo.TABLE] + ["lbf in^-2", "N m", "W s", "k|m", "k|g", "m s^-1",
                                             "kg m^2 s^-2", "BTU_IT h^-1", "1", "J s^-1"]
    for s in specs:
        def f(s: str = s) -> str:
            try:
                return fo.symbol_of(spec_unit(s))
            except fo.OracleError:
                message = "InvalidInput:u"
                raise fo.OracleError(message) from None
        out.append(exact_row("symbol_of", s, f))
    return out


def signature_lookup(
    rows: list[list[str]], triples: dict[tuple[str, str, str], list[list[str]]],
) -> Callable[[str, str, str], list[list[str]]]:
    """Build the signature lookup with the original validation order."""
    krates = {r[0] for r in rows}

    def run(k: str, f: str, v: str) -> list[list[str]]:
        if k not in krates:
            message = "InvalidInput:krate"
            raise fo.OracleError(message)
        if not any(r[0] == k and r[1] == f for r in rows):
            message = "InvalidInput:function"
            raise fo.OracleError(message)
        if (k, f, v) not in triples:
            message = "InvalidInput:variant"
            raise fo.OracleError(message)
        return triples[(k, f, v)]

    return run


def signature_rows() -> list[str]:
    """Rows of arguments, find_argument and check_argument (from tools/glue/signatures.tsv)."""
    lines = (ROOT / "tools" / "glue" / "signatures.tsv").read_text(encoding="utf-8").splitlines()
    rows = [ln.split("\t") for ln in lines if not ln.startswith("#")][1:]
    out = []
    triples: dict[tuple[str, str, str], list[list[str]]] = {}
    for r in rows:
        triples.setdefault((r[0], r[1], r[2]), []).append(r)
    run = signature_lookup(rows, triples)

    keys = [*sorted(triples)[::3], ("ricemath-nope", "x", "si"),
            ("ricemath-psychro", "nope", "si"), ("ricemath-psychro", "sat_vap_pres", "metric"),
            ("ricemath-fluid-friction", "colebrook", "si")]
    for k, f, v in keys:
        def fa(k: str = k, f: str = f, v: str = v) -> str:
            got = run(k, f, v)
            return f"{len(got)}|" + ",".join(f"{r[5]}:{r[3]}" for r in got)
        out.append(exact_row("arguments", f"{k},{f},{v}", fa))
    picks = [(k, f, v, r[5]) for (k, f, v), rs in sorted(triples.items())[::2] for r in rs[:2]]
    picks += [("ricemath-psychro", "sat_vap_pres", "si", "nope"),
              ("ricemath-nope", "a", "si", "b"), ("ricemath-psychro", "moist_air_enthalpy", "x",
                                                  "t_dry_bulb")]
    for k, f, v, name in picks:
        def fb(k: str = k, f: str = f, v: str = v, name: str = name) -> str:
            got = [r for r in run(k, f, v) if r[5] == name]
            if not got:
                message = "InvalidInput:name"
                raise fo.OracleError(message)
            r = got[0]
            return f"{r[3]}|{r[6]}|{r[7]}|{fo.parse_unit(r[7]).text()}"
        out.append(exact_row("find_argument", f"{k},{f},{v},{name}", fb))
    return out + check_argument_rows(rows)


def check_argument_rows(rows: list[list[str]]) -> list[str]:
    """Build check_argument rows in signature-table order."""
    out = []
    caller = {"degC": ["degF", "K", "degC", "degR", "m"], "degF": ["degC", "K", "degF"],
              "Pa": ["psi", "k|Pa", "atm", "m"], "psi": ["Pa", "bar"], "kg/kg": ["lb lb^-1", "1"],
              "J/kg": ["Btu lb^-1", "k|J k|g^-1"], "Btu/lb": ["J kg^-1"],
              "m^3/kg": ["ft^3 lb^-1"], "ft^3/lb": ["m^3 kg^-1"], "m": ["ft", "s"],
              "ft": ["m"], "K": ["degC", "degR"], "degR": ["K", "degF"], "1": ["1", "m"],
              "kg/m^3": ["lb ft^-3"], "lb/ft^3": ["kg m^-3"], "lb/lb": ["1"]}
    done = set()
    for r in rows:
        key = (r[0], r[1], r[2], r[5])
        if r[7] in done or r[7] not in caller:
            continue
        done.add(r[7])
        for c in caller[r[7]]:
            def fc(r: list[str] = r, c: str = c) -> str:
                ratio, pi, z = fo.conversion(spec_unit(c), fo.parse_unit(r[7]))
                return f"{rtext(ratio)};{pi};{rtext(z)}"
            out.append(exact_row("check_argument", ",".join([*key, c]), fc))
    return out


def convert_exact_rows() -> list[str]:
    """Rows of convert_exact."""
    out = []
    cases = [("32/1", "degF", "degC"), ("0/1", "degC", "degF"), ("-40/1", "degC", "degF"),
             ("27315/100", "K", "degC"), ("1/1", "atm", "torr"), ("1/1", "psi", "Pa"),
             ("100/1", "degC", "K"), ("-45967/100", "degF", "K"), ("1/3", "ft", "in"),
             ("1/1", "deg", "rad"), ("1/1", "m", "s"), ("5/2", "mi", "k|m"),
             ("1/1", "Q|m", "q|m"), ("1/1", "BTU_IT h^-1 ft^-2 delta_degF^-1", "W m^-2 K^-1"),
             ("7/1", "rad", "rad"), ("-1/7", "gal", "L")]
    for v, a, b in cases:
        def f(v: str = v, a: str = a, b: str = b) -> str:
            r, pi, z = fo.conversion(spec_unit(a), spec_unit(b))
            if pi != 0:
                message = "NoValue"
                raise fo.OracleError(message)
            return rtext(fo.check_i128((Fr(v) - z) * r))
        out.append(exact_row("convert_exact", f"{v},{a},{b}", f))
    return out


# ---------------------------------------------------------------------------------------------
# Float rows
# ---------------------------------------------------------------------------------------------

LINEAR = [("m", "ft"), ("ft", "m"), ("in", "m"), ("mi", "k|m"), ("lb", "kg"), ("lbf", "N"),
          ("psi", "Pa"), ("Pa", "psi"), ("psi", "k|Pa"), ("atm", "bar"), ("atm", "torr"),
          ("torr", "Pa"), ("mmHg", "Pa"), ("BTU_IT", "J"), ("Btu", "cal_IT"), ("kWh", "M|J"),
          ("hp", "W"), ("gal", "L"), ("L", "m^3"), ("deg", "rad"), ("rad", "deg"),
          ("deg^2", "sr"), ("h", "s"), ("d", "min"),
          ("BTU_IT h^-1 ft^-2 delta_degF^-1", "W m^-2 K^-1"),
          ("W m^-1 K^-1", "BTU_IT h^-1 ft^-1 delta_degF^-1"), ("lbf in^-2", "M|Pa"),
          ("ft^3 lb^-1", "m^3 kg^-1"), ("Q|m", "q|m"), ("q|m", "m"), ("n|m^4 c|m", "m^5"),
          ("m", "s")]
TEMPS = [("K", "degC"), ("degC", "K"), ("degF", "degC"), ("degC", "degF"), ("degF", "K"),
         ("K", "degF"), ("degR", "degF"), ("degF", "degR"), ("degR", "K"),
         ("delta_degF", "delta_degC"), ("degC", "m")]
LIN_VALUES = {"f64": [0.0, 1.0, -2.5, 0.1, 1234.5678, 1e-300, 1e300, 1.7e308, math.nan, math.inf],
              "f32": [0.0, 1.0, -2.5, 0.1, 1234.5678, 1e-30, 1e30, 3.4e38, math.nan, -math.inf]}
TEMP_VALUES = [-459.67, -273.15, -40.0, 0.0, 32.0, 32.0001, 100.0, 212.0, 273.15, 491.67,
               1e6, 1.7e308]


class Ctx:
    """The state of one float file: rows, the largest mirror error, the counts."""

    def __init__(self, t: str) -> None:
        """Start an empty file of type t."""
        self.t = t
        self.rows: list[str] = []
        self.worst = 0.0
        self.zero_rows = 0


def mirror_convert(t: str, v: float, r: Fr, pi: int, z: Fr) -> float | str:
    """Apply the stated method in numpy scalars of type t, returning a value or error code."""
    ty = TYPES[t][0]
    if not math.isfinite(v):
        return "InvalidInput:value"
    rr = fo.round_normal(r, t)
    if rr is None:
        return "NoValue"
    r_t = ty(float(rr))
    if pi != 0:
        with np.errstate(all="ignore"):
            r_t = ty(r_t * ty(float(rg.pi_power(pi, t))))
        if not np.isfinite(r_t) or abs(float(r_t)) < TYPES[t][2]:
            return "NoValue"
    zz = fo.round_normal(z, t)
    if zz is None:
        return "NoValue"
    with np.errstate(all="ignore"):
        y = ty(ty(ty(v) - ty(float(zz))) * r_t)
    if not np.isfinite(y):
        return "NoValue"
    return float(y)


def x_convert(a: str, b: str, v: float) -> float | None:
    """Route X of a conversion: scipy factors, or convert_temperature for the scales."""
    with np.errstate(all="ignore"):
        if a in X_TEMP and b in X_TEMP:
            x = float(sc.convert_temperature(v, X_TEMP[a], X_TEMP[b]))
        else:
            xa, xb = x_spec(a), x_spec(b)
            if xa is None or xb is None:
                return None
            x = float(np.float64(v) * np.float64(xa) / np.float64(xb))
    return x if math.isfinite(x) else None


def x_convert_text(a: str, b: str, v: float) -> float | None:
    """Route X of a conversion between unit texts: as x_convert, with x_text for the factors."""
    a, b = a.strip(" "), b.strip(" ")
    with np.errstate(all="ignore"):
        if a in X_TEMP and b in X_TEMP:
            x = float(sc.convert_temperature(v, X_TEMP[a], X_TEMP[b]))
        else:
            xa, xb = x_text(a), x_text(b)
            if xa is None or xb is None:
                return None
            x = float(np.float64(v) * np.float64(xa) / np.float64(xb))
    return x if math.isfinite(x) else None


def convert_row(ctx: Ctx, function: str, v_in: float, pair: tuple[str, str], *, text: bool = False,
                ) -> None:
    """One float row of convert, converter, convert_slice or convert_text."""
    a, b = pair
    t = ctx.t
    v = to_type(v_in, t) if math.isfinite(v_in) else v_in
    if function == "converter" and not math.isfinite(v) and converter_fails(t, a, b):
        return
    name = "values" if function == "convert_slice" else "value"
    units = f"{a},{b}"
    head = f"{function}\t{ftext(v)}\t{units}"
    if not math.isfinite(v):
        ctx.rows.append(f"{head}\tInvalidInput:{name}\t-\t-\t-\t-")
        return
    try:
        ua, ub = (fo.parse_unit(a), fo.parse_unit(b)) if text else (spec_unit(a), spec_unit(b))
        r, pi, z = fo.conversion(ua, ub)
    except fo.OracleError as e:
        ctx.rows.append(f"{head}\t{e.code}\t-\t-\t-\t-")
        return
    m = mirror_convert(t, v, r, pi, z)
    if isinstance(m, str):
        ctx.rows.append(f"{head}\t{m}\t-\t-\t-\t-")
        return
    exact = (mpmath.mpf(v) - mpmath.mpf(z.numerator) / z.denominator) * (
        mpmath.mpf(r.numerator) / r.denominator) * exact_pi(pi)
    rabs = abs(mpmath.mpf(r.numerator) / r.denominator * exact_pi(pi))
    scale = float(rabs * (abs(mpmath.mpf(v)) + abs(mpmath.mpf(z.numerator) / z.denominator)))
    k = 4.0 if pi == 0 else 8.0
    eps, tiny = TYPES[t][1], TYPES[t][2]
    unit = eps * scale + tiny
    err = abs(mpmath.mpf(m) - exact) / unit
    ctx.worst = max(ctx.worst, float(err))
    if err > k / 2:
        message = f"mirror error {err} above k/2 for {head}"
        raise SystemExit(message)
    if exact == 0:
        ctx.zero_rows += 1
    x = x_convert_text(a, b, v) if text else x_convert(a, b, v)
    ctx.rows.append(f"{head}\t-\t{ftext(float(exact))}\t{ftext(scale)}\t{ftext(k)}\t"
                    f"{'-' if x is None else ftext(x)}")


def factor_row(ctx: Ctx, spec: str) -> None:
    """One float row of factor_value."""
    t = ctx.t
    head = f"factor_value\t-\t{spec}"
    try:
        u = spec_unit(spec)
    except fo.OracleError as e:
        message = f"spec {spec}: {e.code}"
        raise SystemExit(message) from None
    sv = rg.stored_value(u, t)
    if sv is None:
        ctx.rows.append(f"{head}\tNoValue\t-\t-\t-\t-")
        return
    exact = mpmath.mpf(u.factor.numerator) / u.factor.denominator * exact_pi(u.pi)
    k = 0.5 if u.pi == 0 else 2.0
    eps, tiny = TYPES[t][1], TYPES[t][2]
    err = abs(mpmath.mpf(sv.numerator) / sv.denominator - exact) / (eps * abs(exact) + tiny)
    ctx.worst = max(ctx.worst, float(err))
    if err > k:
        message = f"factor mirror error {err} above k for {spec}"
        raise SystemExit(message)
    x = x_spec(spec)
    ctx.rows.append(f"{head}\t-\t{ftext(float(exact))}\t{ftext(float(abs(exact)))}\t{ftext(k)}"
                    f"\t{'-' if x is None else ftext(x)}")


FACTOR_SPECS = [
    *[e.symbol for e in fo.TABLE], *[f"{p[0]}|m" for p in fo.PREFIXES], "deg^2", "deg^-1",
    "deg^-4", "deg^3 m", "lbf in^-2", "BTU_IT h^-1 ft^-2 delta_degF^-1", "n|m^4 c|m",
    "q|g", "q|m q|g^-1", "Q|m^1 k|g", "gal min^-1", "mi h^-1", "k|m h^-1",
    "ft^3 lb^-1", "lb ft^-3",
]
TEXTS = [(1.0, "psi", "Pa"), (2.5, "kg*m/s^2", "lbf"), (100.0, "degC", "degF"),
         (1.0, "W/(m^2*K)", "BTU_IT/(h*ft^2*delta_degF)"),
         (1.0, "BTU_IT/(h*ft^2*degF)", "W/(m^2*K)"), (1.0, "m", "fff"), (1.0, "m", "kft"),
         (math.nan, "m", "ft"), (1.0, "m", "s"), (1.0, "km/h", "m/s"), (60.0, "mi/h", "km/h"),
         (1.0, "kWh", "BTU_IT"), (1.0, "gal/min", "L/s"), (180.0, "deg", "rad"),
         (14.7, "psi", "atm"), (1.0, "mmHg", "torr"), (1.0, "(", "m"), (1.0, "m", "m^"),
         (32.0, "degF", "degC"), (-40.0, " degF", "degC "), (37.0, "degC", "(degF)"),
         (1.0, "J/(kg*K)", "Btu/(lb*delta_degR)"), (1.0, "J/(kg*K)", "Btu/(lb*degR)"),
         (1e300, "m", "ft"), (1.7e308, "m", "ft"), (5.0, "µm", "nm"),
         (1.0, "ft^3/lb", "m^3/kg"), (0.25, "deg^2", "sr")]


def converter_fails(t: str, a: str, b: str) -> bool:
    """Whether constructing the converter fails before apply can check a value."""
    try:
        r, pi, z = fo.conversion(spec_unit(a), spec_unit(b))
    except fo.OracleError:
        return True
    rr = fo.round_normal(r, t)
    if rr is None or fo.round_normal(z, t) is None:
        return True
    if pi != 0:
        ty = TYPES[t][0]
        with np.errstate(all="ignore"):
            ratio = ty(ty(float(rr)) * ty(float(rg.pi_power(pi, t))))
        return not np.isfinite(ratio) or abs(float(ratio)) < TYPES[t][2]
    return False


def float_file(t: str) -> Ctx:
    """All rows of one float file."""
    ctx = Ctx(t)
    for s in FACTOR_SPECS:
        factor_row(ctx, s)
    for function in ("convert", "converter", "convert_slice"):
        for a, b in LINEAR:
            for v in LIN_VALUES[t]:
                convert_row(ctx, function, v, (a, b))
        for a, b in TEMPS:
            for v in TEMP_VALUES:
                vv = 3.4e38 if (t == "f32" and v == 1.7e308) else v
                convert_row(ctx, function, vv, (a, b))
    for v, a, b in TEXTS:
        convert_row(ctx, "convert_text", v, (a, b), text=True)
    return ctx


# ---------------------------------------------------------------------------------------------
# Output
# ---------------------------------------------------------------------------------------------


def versions() -> str:
    """Build the versions line of the headers."""
    return (f"python {sys.version.split()[0]}; mpmath {mpmath.__version__}; numpy "
            f"{np.__version__}; scipy {scipy.__version__}")


def write(path: pathlib.Path, header: list[str], columns: str, rows: list[str]) -> None:
    """Write one fixture file."""
    path.write_text("\n".join([*header, columns, *rows]) + "\n", encoding="utf-8")


def main() -> int:
    """Generate every output and the MANIFEST."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    date = ap.parse_args().date
    (ROOT / "src" / "generated" / "units.rs").write_text(units_rs(), encoding="utf-8")
    head0 = f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; {versions()}"
    ex = (algebra_rows() + lookup_rows() + parse_rows() + format_rows() + signature_rows()
          + convert_exact_rows())
    write(FIX / "exact.tsv", [
        head0,
        "# exact results; args and value in the layout of PLAN.md, section 'Fixture layout'",
        ("# route O: the exact definitions and algebra of tools/oracle/formulas.py (Python "
        "Fraction); route S: a second chain of units for every table unit agrees exactly"),
        ("# route X: x = the factor of a unit result from scipy.constants (an expression "
        "evaluated by Python with the scipy factors); |factor - x| <= 8 eps |x|; no x for the "
        "mmHg (scipy.constants.mmHg is the torr) and the degree Celsius and Fahrenheit scales"),
        ("# error: NoValue, InvalidInput:<argument>, Syntax@<byte>, UnknownUnit@<byte>, "
        "PrefixNotAllowed@<byte>, AffineInCompound@<byte>, DimensionMismatch"),
    ], "function\targs\terror\tvalue\tx", ex)
    counts = {}
    for t, name in (("f64", "values.tsv"), ("f32", "values_f32.tsv")):
        ctx = float_file(t)
        counts[t] = (len(ctx.rows), ctx.worst, ctx.zero_rows)
        write(FIX / name, [
            head0,
            (f"# float rows of type {t}; value and units in the layout of PLAN.md, section "
            "'Fixture layout'"),
            ("# route O: o = the exact result (Fraction and mpmath at 60 digits, rounded to f64 "
            "for this column); bound |y - o| <= k (eps scale + tiny), eps and tiny of the type"),
            ("# convert, converter, convert_slice, convert_text: scale = |ratio pi^pi| (|value| + "
            "|zero|), k = 4 (8 when pi != 0); factor_value: scale = |o|, k = 0.5 (one rounding; "
            "2 when pi != 0)"),
            (f"# float mirror of the stated method (numpy {t}): largest error "
            f"{ctx.worst:.3f} units; rows with an exact 0: {ctx.zero_rows}"),
            ("# route X: x = scipy.constants factors (float64) or "
            "scipy.constants.convert_temperature; |y - x| <= bound + |x - o|"),
            "# error: NoValue or InvalidInput:<argument>, and the error codes of exact.tsv",
        ], "function\tvalue\tunits\terror\to\tscale\tk\tx", ctx.rows)
    lines = ["# sha256 data-rows path (written by tools/oracle/gen_fixtures.py)"]
    files = ["tests/fixtures/values.tsv", "tests/fixtures/values_f32.tsv",
             "tests/fixtures/exact.tsv", "src/generated/units.rs", "src/generated/signatures.rs",
             "tools/glue/signatures.tsv", "tools/glue/gen_signatures.py",
             "tools/oracle/formulas.py", "tools/oracle/rustgen.py",
             "tools/oracle/gen_fixtures.py"]
    for rel in files:
        data = (ROOT / rel).read_bytes()
        n = 0
        if rel.startswith("tests/fixtures/"):
            n = sum(1 for ln in data.decode().splitlines() if not ln.startswith("#")) - 1
        lines.append(f"{hashlib.sha256(data).hexdigest()} {n} {rel}")
    (FIX / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"gen_fixtures: exact {len(ex)} rows; f64 {counts['f64']}; f32 {counts['f32']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
