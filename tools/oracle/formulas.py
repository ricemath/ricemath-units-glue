"""Oracle of ricemath-units-glue (exact unit definitions, algebra, lookup, parser, conversion map).

Python `Fraction` only (route O and route S).

Route O: each unit is defined by its stated definition in SI base units (an exact decimal or
rational number). Route S: the same unit is reached by a second chain of other units (for example
psi from lbf and in, BTU_IT from cal_IT, the pound and the degree Fahrenheit). The generator stops
when the two routes differ. The degree of angle is (1/180) pi rad: a factor is a rational number
times an integer power of pi.

Sources (all read: none): the SI Brochure (BIPM) and NIST SP 811 for the exact definitions; the
numbers here are the definitions as they are commonly known (inch = 0.0254 m, lb = 0.45359237 kg,
g_n = 9.80665 m/s^2, BTU_IT = 1055.05585262 J, cal_IT = 4.1868 J, atm = 101325 Pa).
"""

from __future__ import annotations

from dataclasses import dataclass
from fractions import Fraction as Fr

BASE_COUNT = 7
# The order of the exponents: mass, length, time, current, temperature, amount, luminous intensity.
BASE_UNITS = ("kg", "m", "s", "A", "K", "mol", "cd")
MAX_EXPONENT = 99
MAX_DEPTH = 8
MAX_PI = 4
I128 = 2**127 - 1
I32 = 2**31 - 1
NO_VALUE = "NoValue"
INVALID_N = "InvalidInput:n"
INVALID_U = "InvalidInput:u"
UNKNOWN_UNIT = "UnknownUnit@0"
PFX = True  # the table row accepts an SI prefix
NOPFX = False  # the table row refuses an SI prefix


class OracleError(Exception):
    """An error of the oracle: the code of the fixture column `error`."""

    def __init__(self, code: str) -> None:
        """Keep the code (`NoValue`, `InvalidInput:<name>`, `Syntax@<p>`, ...)."""
        super().__init__(code)
        self.code = code


def check_i128(f: Fr) -> Fr:
    """Return `f` when its numerator and denominator fit in i128, else NoValue."""
    if abs(f.numerator) > I128 or f.denominator > I128:
        raise OracleError(NO_VALUE)
    return f


def check_dim(d: tuple[int, ...]) -> tuple[int, ...]:
    """Return `d` when every exponent fits in i32, else NoValue."""
    if any(abs(e) > I32 or e < -I32 - 1 for e in d):
        raise OracleError(NO_VALUE)
    return d


@dataclass(frozen=True)
class U:
    """A unit: SI value = (v + offset) * factor * pi**pi, dimension `dim`."""

    dim: tuple[int, ...]
    factor: Fr
    pi: int = 0
    offset: Fr = Fr(0)

    def affine(self) -> bool:
        """Return True for an absolute temperature scale with an offset (degC, degF)."""
        return self.offset != 0

    def text(self) -> str:
        """Return the exact text form of the fixtures: `dims;num/den;pi;onum/oden`."""
        d = ",".join(str(e) for e in self.dim)
        f, o = self.factor, self.offset
        return f"{d};{f.numerator}/{f.denominator};{self.pi};{o.numerator}/{o.denominator}"


DIM_KEYS = ("m", "l", "t", "i", "th", "n", "j")


def dim(**exps: int) -> tuple[int, ...]:
    """Return the dimension tuple; the keywords are m, l, t, i, th, n, j (default 0)."""
    unknown = set(exps) - set(DIM_KEYS)
    if unknown:
        msg = f"unknown dimension keyword: {sorted(unknown)}"
        raise TypeError(msg)
    return tuple(exps.get(k, 0) for k in DIM_KEYS)


ONE = U(dim(), Fr(1))


def checked_unit(d: tuple[int, ...], f: Fr, pi: int) -> U:
    """Return a linear unit after the range checks of the crate (i32 exponents, i128 factor)."""
    if abs(pi) > MAX_PI:
        raise OracleError(NO_VALUE)
    return U(check_dim(d), check_i128(f), pi)


def linear_operand(u: U, name: str) -> None:
    """Refuse an affine operand: InvalidInput with the argument name."""
    if u.affine():
        code = f"InvalidInput:{name}"
        raise OracleError(code)


def product(a: U, b: U) -> U:
    """Return the product unit."""
    linear_operand(a, "a")
    linear_operand(b, "b")
    d = tuple(x + y for x, y in zip(a.dim, b.dim, strict=True))
    return checked_unit(d, a.factor * b.factor, a.pi + b.pi)


def quotient(a: U, b: U) -> U:
    """Return the quotient unit."""
    linear_operand(a, "a")
    linear_operand(b, "b")
    d = tuple(x - y for x, y in zip(a.dim, b.dim, strict=True))
    return checked_unit(d, a.factor / b.factor, a.pi - b.pi)


def power(u: U, k: int) -> U:
    """Return the integer power; a negative k gives the reciprocal power.

    NoValue when the reduced factor leaves i128 (a reduced fraction stays reduced under a power).
    """
    linear_operand(u, "u")
    d = tuple(e * k for e in u.dim)
    bits = max(abs(u.factor.numerator).bit_length(), u.factor.denominator.bit_length())
    if abs(k) * (bits - 1) > 127:
        raise OracleError(NO_VALUE)
    return checked_unit(d, u.factor**k, u.pi * k)


def iroot(x: int, n: int) -> int | None:
    """Return the integer n-th root of x >= 0 when it is exact, else None (binary search)."""
    lo, hi = 0, 1 << (x.bit_length() // n + 1)
    while lo < hi:
        mid = (lo + hi) // 2
        if mid**n < x:
            lo = mid + 1
        else:
            hi = mid
    return lo if lo**n == x else None


def root(u: U, n: int) -> U:
    """Return the n-th root (n >= 1).

    Every exponent, the pi power, the numerator and the denominator must be exact n-th powers or
    multiples of n, else InvalidInput:u.
    """
    linear_operand(u, "u")
    if n < 1:
        raise OracleError(INVALID_N)
    if any(e % n for e in u.dim) or u.pi % n:
        raise OracleError(INVALID_U)
    num, den = u.factor.numerator, u.factor.denominator
    rn, rd = iroot(abs(num), n), iroot(den, n)
    if rn is None or rd is None or (num < 0 and n % 2 == 0):
        raise OracleError(INVALID_U)
    sign = -1 if num < 0 else 1
    return U(tuple(e // n for e in u.dim), Fr(sign * rn, rd), u.pi // n)


# ---------------------------------------------------------------------------------------------
# The unit table: (symbol, name, kind, prefixable, route O unit, route S function, alias of)
# ---------------------------------------------------------------------------------------------

M_ = U(dim(l=1), Fr(1))
KG = U(dim(m=1), Fr(1))
S_ = U(dim(t=1), Fr(1))
A_ = U(dim(i=1), Fr(1))
K_ = U(dim(th=1), Fr(1))
MOL = U(dim(n=1), Fr(1))
CD = U(dim(j=1), Fr(1))

INCH = Fr("0.0254")
LB = Fr("0.45359237")
G_N = Fr("9.80665")
BTU_IT = Fr("1055.05585262")
CAL_IT = Fr("4.1868")
ATM = Fr(101325)


def lin(d: tuple[int, ...], f: Fr | int | str, pi: int = 0) -> U:
    """Return a linear unit."""
    return U(d, Fr(f), pi)


@dataclass(frozen=True)
class Entry:
    """One row of the unit table."""

    symbol: str
    name: str
    kind: str
    prefixable: bool
    o: U


def _o_table() -> list[Entry]:
    """Route O: the definitions in SI base units."""
    e = Entry
    return [
        e("m", "metre", "si-base", PFX,M_),
        e("kg", "kilogram", "si-base", NOPFX, KG),
        e("g", "gram", "si-base", PFX,lin(dim(m=1), Fr(1, 1000))),
        e("s", "second", "si-base", PFX,S_),
        e("A", "ampere", "si-base", PFX,A_),
        e("K", "kelvin", "si-base", PFX,K_),
        e("mol", "mole", "si-base", PFX,MOL),
        e("cd", "candela", "si-base", PFX,CD),
        e("rad", "radian", "si-derived", PFX,lin(dim(), 1)),
        e("sr", "steradian", "si-derived", PFX,lin(dim(), 1)),
        e("Hz", "hertz", "si-derived", PFX,lin(dim(t=-1), 1)),
        e("N", "newton", "si-derived", PFX,lin(dim(m=1, l=1, t=-2), 1)),
        e("Pa", "pascal", "si-derived", PFX,lin(dim(m=1, l=-1, t=-2), 1)),
        e("J", "joule", "si-derived", PFX,lin(dim(m=1, l=2, t=-2), 1)),
        e("W", "watt", "si-derived", PFX,lin(dim(m=1, l=2, t=-3), 1)),
        e("C", "coulomb", "si-derived", PFX,lin(dim(t=1, i=1), 1)),
        e("V", "volt", "si-derived", PFX,lin(dim(m=1, l=2, t=-3, i=-1), 1)),
        e("F", "farad", "si-derived", PFX,lin(dim(m=-1, l=-2, t=4, i=2), 1)),
        e("ohm", "ohm", "si-derived", PFX,lin(dim(m=1, l=2, t=-3, i=-2), 1)),
        e("S", "siemens", "si-derived", PFX,lin(dim(m=-1, l=-2, t=3, i=2), 1)),
        e("Wb", "weber", "si-derived", PFX,lin(dim(m=1, l=2, t=-2, i=-1), 1)),
        e("T", "tesla", "si-derived", PFX,lin(dim(m=1, t=-2, i=-1), 1)),
        e("H", "henry", "si-derived", PFX,lin(dim(m=1, l=2, t=-2, i=-2), 1)),
        e("degC", "degree Celsius", "si-derived", NOPFX, U(dim(th=1), Fr(1), 0, Fr("273.15"))),
        e("lm", "lumen", "si-derived", PFX,lin(dim(j=1), 1)),
        e("lx", "lux", "si-derived", PFX,lin(dim(l=-2, j=1), 1)),
        e("Bq", "becquerel", "si-derived", PFX,lin(dim(t=-1), 1)),
        e("Gy", "gray", "si-derived", PFX,lin(dim(l=2, t=-2), 1)),
        e("Sv", "sievert", "si-derived", PFX,lin(dim(l=2, t=-2), 1)),
        e("kat", "katal", "si-derived", PFX,lin(dim(t=-1, n=1), 1)),
        e("L", "litre", "si-accepted", PFX,lin(dim(l=3), Fr(1, 1000))),
        e("l", "litre", "si-accepted", PFX,lin(dim(l=3), Fr(1, 1000))),
        e("bar", "bar", "si-accepted", PFX,lin(dim(m=1, l=-1, t=-2), 100000)),
        e("min", "minute", "si-accepted", NOPFX, lin(dim(t=1), 60)),
        e("h", "hour", "si-accepted", NOPFX, lin(dim(t=1), 3600)),
        e("d", "day", "si-accepted", NOPFX, lin(dim(t=1), 86400)),
        e("deg", "degree (angle)", "si-accepted", NOPFX, lin(dim(), Fr(1, 180), 1)),
        e("in", "inch", "customary", NOPFX, lin(dim(l=1), INCH)),
        e("ft", "foot", "customary", NOPFX, lin(dim(l=1), INCH * 12)),
        e("mi", "mile (international)", "customary", NOPFX, lin(dim(l=1), INCH * 12 * 5280)),
        e("lb", "pound (mass, avoirdupois)", "customary", NOPFX, lin(dim(m=1), LB)),
        e("lbm", "pound (mass, avoirdupois)", "customary", NOPFX, lin(dim(m=1), LB)),
        e("lbf", "pound-force", "customary", NOPFX, lin(dim(m=1, l=1, t=-2), LB * G_N)),
        e("psi", "pound-force per square inch", "customary", NOPFX,
          lin(dim(m=1, l=-1, t=-2), LB * G_N / INCH**2)),
        e("atm", "standard atmosphere", "customary", NOPFX, lin(dim(m=1, l=-1, t=-2), ATM)),
        e("torr", "torr", "customary", NOPFX, lin(dim(m=1, l=-1, t=-2), ATM / 760)),
        e("Torr", "torr", "customary", NOPFX, lin(dim(m=1, l=-1, t=-2), ATM / 760)),
        e("mmHg", "millimetre of mercury (conventional)", "customary", NOPFX,
          lin(dim(m=1, l=-1, t=-2), Fr("13595.1") * Fr(1, 1000) * G_N)),
        e("BTU_IT", "British thermal unit (IT)", "customary", NOPFX,
          lin(dim(m=1, l=2, t=-2), BTU_IT)),
        e("Btu", "British thermal unit (IT)", "customary", NOPFX,
          lin(dim(m=1, l=2, t=-2), BTU_IT)),
        e("cal_IT", "calorie (IT)", "customary", NOPFX, lin(dim(m=1, l=2, t=-2), CAL_IT)),
        e("kWh", "kilowatt hour", "customary", NOPFX, lin(dim(m=1, l=2, t=-2), 3600000)),
        e("hp", "horsepower (mechanical)", "customary", NOPFX,
          lin(dim(m=1, l=2, t=-3), 550 * INCH * 12 * LB * G_N)),
        e("gal", "gallon (US liquid)", "customary", NOPFX, lin(dim(l=3), 231 * INCH**3)),
        e("degR", "degree Rankine", "temperature", NOPFX, lin(dim(th=1), Fr(5, 9))),
        e("degF", "degree Fahrenheit", "temperature", NOPFX,
          U(dim(th=1), Fr(5, 9), 0, Fr("459.67"))),
        e("delta_degC", "kelvin (a difference in degree Celsius)", "temperature", NOPFX,
          lin(dim(th=1), 1)),
        e("delta_degF", "a difference in degree Fahrenheit", "temperature", NOPFX,
          lin(dim(th=1), Fr(5, 9))),
    ]


TABLE = _o_table()
BY_SYMBOL = {e.symbol: e for e in TABLE}

PREFIXES = [
    ("Q", "quetta", 30), ("R", "ronna", 27), ("Y", "yotta", 24), ("Z", "zetta", 21),
    ("E", "exa", 18), ("P", "peta", 15), ("T", "tera", 12), ("G", "giga", 9),
    ("M", "mega", 6), ("k", "kilo", 3), ("h", "hecto", 2), ("da", "deca", 1),
    ("d", "deci", -1), ("c", "centi", -2), ("m", "milli", -3), ("u", "micro", -6),
    ("µ", "micro", -6), ("n", "nano", -9), ("p", "pico", -12), ("f", "femto", -15),
    ("a", "atto", -18), ("z", "zepto", -21), ("y", "yocto", -24), ("r", "ronto", -27),
    ("q", "quecto", -30),
]
PREFIX_BY = {p[0]: p for p in PREFIXES}


def u_of(symbol: str) -> U:
    """Return the route O unit of a table symbol."""
    return BY_SYMBOL[symbol].o


def chain(*items: tuple[str, int]) -> U:
    """Route S: the product of table units to integer powers, by the oracle algebra."""
    out = ONE
    for sym, k in items:
        out = product(out, power(u_of(sym), k))
    return out


def scaled(f: Fr | int | str, u: U) -> U:
    """Return a number times a linear unit."""
    return U(u.dim, Fr(f) * u.factor, u.pi)


def route_s() -> dict[str, U]:
    """Route S: each unit from a second chain of other units (or of the base units)."""
    turn = U(dim(), Fr(2), 1)  # one turn = 2 pi rad; deg = turn / 360
    s = {
        "m": scaled(Fr(10000, 3048), u_of("ft")),
        "kg": scaled(1000, u_of("g")),
        "g": scaled(Fr(1, 1000), u_of("kg")),
        "s": scaled(Fr(1, 60), u_of("min")),
        "A": chain(("C", 1), ("s", -1)),
        "K": u_of("delta_degC"),
        "mol": chain(("kat", 1), ("s", 1)),
        "cd": chain(("lm", 1), ("sr", -1)),
        "rad": chain(("m", 1), ("m", -1)),
        "sr": chain(("m", 2), ("m", -2)),
        "Hz": chain(("s", -1)),
        "N": chain(("kg", 1), ("m", 1), ("s", -2)),
        "Pa": chain(("N", 1), ("m", -2)),
        "J": chain(("Pa", 1), ("m", 3)),
        "W": chain(("V", 1), ("A", 1)),
        "C": chain(("A", 1), ("s", 1)),
        "V": chain(("J", 1), ("C", -1)),
        "F": chain(("C", 1), ("V", -1)),
        "ohm": chain(("W", 1), ("A", -2)),
        "S": chain(("A", 1), ("V", -1)),
        "Wb": chain(("V", 1), ("s", 1)),
        "T": chain(("Wb", 1), ("m", -2)),
        "H": chain(("Wb", 1), ("A", -1)),
        "lm": chain(("cd", 1), ("sr", 1)),
        "lx": chain(("lm", 1), ("m", -2)),
        "Bq": chain(("s", -1)),
        "Gy": chain(("J", 1), ("kg", -1)),
        "Sv": chain(("J", 1), ("kg", -1)),
        "kat": chain(("mol", 1), ("s", -1)),
        "L": power(scaled(Fr(1, 10), u_of("m")), 3),
        "l": power(scaled(Fr(1, 10), u_of("m")), 3),
        "bar": scaled(Fr(1, 10) * 10**6, u_of("Pa")),
        "min": scaled(Fr(1, 60), u_of("h")),
        "h": scaled(60 * 60, u_of("s")),
        "d": scaled(24, u_of("h")),
        "deg": scaled(Fr(1, 360), turn),
        "in": scaled(Fr("0.9144") / 36, u_of("m")),
        "ft": scaled(12, u_of("in")),
        "mi": scaled(5280, u_of("ft")),
        "lb": scaled(7000 * Fr("64.79891") / 1000, u_of("g")),
        "lbm": scaled(7000 * Fr("64.79891") / 1000, u_of("g")),
        "lbf": scaled(Fr("4.4482216152605"), u_of("N")),
        "psi": scaled(144, chain(("lbf", 1), ("ft", -2))),
        "atm": scaled(Fr("1.01325"), u_of("bar")),
        "torr": scaled(Fr(1, 760), u_of("atm")),
        "Torr": scaled(Fr(1, 760), u_of("atm")),
        "mmHg": scaled(Fr("133.322387415"), u_of("Pa")),
        "BTU_IT": scaled(Fr(5, 9), chain(("cal_IT", 1), ("g", -1), ("K", -1), ("lb", 1),
                                         ("K", 1))),
        "Btu": scaled(Fr(5, 9), chain(("cal_IT", 1), ("g", -1), ("lb", 1))),
        "cal_IT": scaled(Fr(9, 5), chain(("BTU_IT", 1), ("lb", -1), ("g", 1))),
        "kWh": scaled(1000 * 3600, chain(("W", 1), ("s", 1))),
        "hp": scaled(Fr("745.69987158227022"), u_of("W")),
        "gal": scaled(Fr("3.785411784"), u_of("L")),
        "degR": u_of("delta_degF"),
        "delta_degC": u_of("K"),
        "delta_degF": scaled(Fr(5, 9), u_of("K")),
    }
    # The affine scales: from the Celsius scale, F = C * 9/5 + 32, so
    # K = (F - 32) * 5/9 + 273.15 = (F + (273.15 * 9/5 - 32)) * 5/9.
    s["degC"] = U(dim(th=1), Fr(1), 0, Fr(27315, 100))
    s["degF"] = U(dim(th=1), Fr(5, 9), 0, Fr(27315, 100) * Fr(9, 5) - 32)
    return s


# ---------------------------------------------------------------------------------------------
# Rounding to a binary float (route O: integer arithmetic; route S in the generator: mpmath)
# ---------------------------------------------------------------------------------------------

FORMATS = {"f64": (53, -1022, 1023), "f32": (24, -126, 127)}


def round_normal(f: Fr, fmt: str) -> Fr | None:
    """Return the correctly rounded value (nearest, ties to even) of `f` in the format.

    None when |f| is below the smallest normal value or the rounded value overflows. 0 gives 0.
    """
    p, emin, emax = FORMATS[fmt]
    if f == 0:
        return Fr(0)
    sign = -1 if f < 0 else 1
    a, b = abs(f.numerator), f.denominator
    e = a.bit_length() - b.bit_length()
    if Fr(a, b) < Fr(2) ** e:
        e -= 1
    if e < emin:
        return None
    scale = Fr(2) ** (e - p + 1)
    q, r = divmod(Fr(a, b) / scale, 1)
    q = int(q)
    if r > Fr(1, 2) or (r == Fr(1, 2) and q % 2 == 1):
        q += 1
    if q == 2**p:
        q //= 2
        e += 1
        scale *= 2
    if e > emax:
        return None
    return sign * q * scale


# ---------------------------------------------------------------------------------------------
# Lookup of a symbol, the parser of unit text, conversion
# ---------------------------------------------------------------------------------------------


def find_unit(symbol: str) -> U:
    """Apply the lookup rule of the crate (spec/lookup.yaml): exact symbol, else prefix + base."""
    if symbol in BY_SYMBOL:
        return BY_SYMBOL[symbol].o
    for plen in (2, 1):
        head, rest = symbol[:plen], symbol[plen:]
        if len(symbol) > plen and head in PREFIX_BY and rest in BY_SYMBOL:
            entry = BY_SYMBOL[rest]
            if not entry.prefixable:
                msg = "PrefixNotAllowed@0"
                raise OracleError(msg)
            return U(entry.o.dim, check_i128(entry.o.factor * Fr(10) ** PREFIX_BY[head][2]),
                     entry.o.pi)
    raise OracleError(UNKNOWN_UNIT)


def find_prefix(symbol: str) -> tuple[str, str, int]:
    """Return the prefix of a symbol, exact match; UnknownUnit@0 when there is none."""
    if symbol in PREFIX_BY:
        return PREFIX_BY[symbol]
    raise OracleError(UNKNOWN_UNIT)


class Parser:
    """Recursive descent over the grammar of spec/parse.yaml; evaluates left to right."""

    def __init__(self, text: str) -> None:
        """Start at byte 0 of the UTF-8 text."""
        self.b = text.encode("utf-8")
        self.i = 0
        self.depth = 0

    def ws(self) -> None:
        """Skip spaces."""
        while self.i < len(self.b) and self.b[self.i] == 0x20:
            self.i += 1

    def peek(self) -> int | None:
        """Return the next byte, or None at the end."""
        return self.b[self.i] if self.i < len(self.b) else None

    def expr(self) -> U:
        """Parse `expr := term (op term)*`."""
        left = self.term()
        while True:
            self.ws()
            c = self.peek()
            if c not in (ord("*"), ord("/")):
                return left
            self.i += 1
            right = self.term()
            left = product(left, right) if c == ord("*") else quotient(left, right)

    def term(self) -> U:
        """Parse `term := atom ('^' int)?`."""
        base = self.atom()
        self.ws()
        if self.peek() != ord("^"):
            return base
        self.i += 1
        self.ws()
        k = self.integer()
        return power(base, k)

    def integer(self) -> int:
        """Parse `int := ['+'|'-'] digits`, |value| <= 99."""
        start = self.i
        sign = 1
        if self.peek() in (ord("+"), ord("-")):
            sign = -1 if self.peek() == ord("-") else 1
            self.i += 1
        d0 = self.i
        while self.peek() is not None and ord("0") <= self.peek() <= ord("9"):
            self.i += 1
        if self.i == d0:
            raise self.syntax(self.i)
        v = int(self.b[d0:self.i].decode())
        if v > MAX_EXPONENT:
            raise self.syntax(start)
        return sign * v

    @staticmethod
    def error(kind: str, pos: int) -> OracleError:
        """Return the oracle error `<kind>@<pos>`."""
        return OracleError(f"{kind}@{pos}")

    def syntax(self, pos: int) -> OracleError:
        """Return the oracle error `Syntax@<pos>`."""
        kind = "Syntax"
        return self.error(kind, pos)

    def atom(self) -> U:
        """Parse `atom := symbol | '1' | '(' expr ')'`."""
        self.ws()
        c = self.peek()
        if c == ord("("):
            if self.depth == MAX_DEPTH:
                raise self.syntax(self.i)
            self.depth += 1
            self.i += 1
            inner = self.expr()
            self.ws()
            if self.peek() != ord(")"):
                raise self.syntax(self.i)
            self.i += 1
            self.depth -= 1
            return inner
        if c == ord("1"):
            self.i += 1
            return ONE
        return self.symbol()

    def symbol(self) -> U:
        """Parse a unit symbol and look it up; an affine unit is refused in a compound."""
        start = self.i
        while True:
            c = self.peek()
            if c is None:
                break
            if c == 0xC2 and self.i + 1 < len(self.b) and self.b[self.i + 1] == 0xB5:
                self.i += 2
                continue
            if c < 0x80 and (chr(c).isalpha() or c == ord("_")):
                self.i += 1
                continue
            break
        if self.i == start:
            raise self.syntax(start)
        sym = self.b[start:self.i].decode("utf-8")
        try:
            u = find_unit(sym)
        except OracleError as e:
            raise OracleError(e.code.replace("@0", f"@{start}")) from None
        if u.affine():
            kind = "AffineInCompound"
            raise self.error(kind, start)
        return u


def parse_unit(text: str) -> U:
    """Parse unit text by the grammar of spec/parse.yaml."""
    trimmed = text.strip(" ")
    if trimmed in BY_SYMBOL and BY_SYMBOL[trimmed].o.affine():
        return BY_SYMBOL[trimmed].o
    p = Parser(text)
    u = p.expr()
    p.ws()
    if p.i != len(p.b):
        raise p.syntax(p.i)
    return u


def conversion(a: U, b: U) -> tuple[Fr, int, Fr]:
    """Return the exact map from unit a to unit b: v_b = (v_a - zero) * ratio * pi**pi."""
    if a.dim != b.dim:
        msg = "DimensionMismatch"
        raise OracleError(msg)
    ratio = check_i128(a.factor / b.factor)
    pi = a.pi - b.pi
    if abs(pi) > I32 or (pi != 0 and (a.affine() or b.affine())):
        raise OracleError(NO_VALUE)
    # v_b = (v_a + oa) fa / fb - ob, and v_b = 0 at v_a = ob fb / fa - oa (offsets need pi = 0).
    zero = check_i128(b.offset * b.factor / a.factor - a.offset)
    return ratio, pi, zero


BASE_ORDER = BASE_UNITS


def format_base(d: tuple[int, ...]) -> str:
    """Return the SI base form of a dimension: `kg*m^2*s^-3*A^-1`; `1` for a dimensionless one."""
    parts = []
    for sym, e in zip(BASE_ORDER, d, strict=True):
        if e == 1:
            parts.append(sym)
        elif e != 0:
            parts.append(f"{sym}^{e}")
    return "*".join(parts) if parts else "1"


def symbol_of(u: U) -> str:
    """Return the first table symbol whose unit equals u exactly; UnknownUnit@0 when none does."""
    for e in TABLE:
        if e.o == u:
            return e.symbol
    raise OracleError(UNKNOWN_UNIT)
