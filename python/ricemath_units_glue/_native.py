# Copyright (c) 2026 Kevin J. Rice
"""Mirror the C ABI and load the caller-selected shared library."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The selected C library could not be loaded."""


def _struct(name: str, fields: list) -> type:
    return type(name, (ct.Structure,), {"_fields_": fields})


I128 = _struct("I128", [("lo", ct.c_uint64), ("hi", ct.c_int64)])
Rational = _struct("Rational", [("num", I128), ("den", I128)])
Conversion = _struct("Conversion", [("ratio", Rational), ("pi", ct.c_int32), ("zero", Rational)])
Text = _struct("Text", [("ptr", ct.POINTER(ct.c_uint8)), ("len", ct.c_size_t)])
Prefix = _struct("Prefix", [("symbol", Text), ("name", Text), ("exponent", ct.c_int32)])
Detail = _struct(
    "Detail",
    [("code", ct.c_int32), ("set", ct.c_uint32)]
    + [
        (n, t)
        for n, t in [
            ("expected", ct.c_uint64),
            ("found", ct.c_uint64),
            ("index", ct.c_uint64),
            ("expected_value", ct.c_double),
            ("found_value", ct.c_double),
            ("field", ct.c_char * 32),
            ("reason", ct.c_char * 128),
        ]
    ],
)
PROTOTYPES = []
for suffix, scalar in [("", ct.c_double), ("_f32", ct.c_float)]:
    unit = _struct(
        "Unit" + suffix,
        [("exponents", ct.c_int32 * 7), ("pi", ct.c_int32)]
        + [(n, I128) for n in ("factor_num", "factor_den", "offset_num", "offset_den")]
        + [("value", scalar)],
    )
    argument = _struct(
        "Argument" + suffix,
        [(n, Text) for n in ("krate", "function", "variant", "name", "stated", "expression")]
        + [("role", ct.c_int32), ("unit", unit)],
    )
    p, r, c, d = map(ct.POINTER, (unit, Rational, Conversion, Detail))
    text, size = ct.c_char_p, ct.c_size_t
    for name, inputs, output in [
        ("product", [p, p], p),
        ("quotient", [p, p], p),
        ("power", [p, ct.c_int32], p),
        ("root", [p, ct.c_int32], p),
        ("factor_value", [p], ct.POINTER(scalar)),
        ("conversion", [p, p], c),
        ("convert", [scalar, p, p], ct.POINTER(scalar)),
        ("convert_exact", [r, p, p], r),
        (
            "format_base",
            [ct.POINTER(ct.c_int32 * 7), ct.POINTER(ct.c_uint8), size],
            ct.POINTER(size),
        ),
        ("symbol_of", [p], ct.POINTER(Text)),
        ("find_unit", [text, size], p),
        ("find_prefix", [text, size], ct.POINTER(Prefix)),
        ("parse_unit", [text, size], p),
        ("convert_text", [scalar, text, size, text, size], ct.POINTER(scalar)),
        ("arguments", [text, size] * 3 + [ct.POINTER(argument), size], ct.POINTER(size)),
        ("find_argument", [text, size] * 4, ct.POINTER(argument)),
        ("check_argument", [ct.POINTER(argument), p], c),
    ]:
        PROTOTYPES.append((name + suffix, [*inputs, output, d], ct.c_int32))
PROTOTYPES = [row for pair in zip(PROTOTYPES[:17], PROTOTYPES[17:], strict=True) for row in pair]
PROTOTYPES += [
    ("error_kind", [ct.c_int32], ct.c_int32),
    ("error_kind_name", [ct.c_int32], ct.c_char_p),
    ("version", [], ct.c_char_p),
]


def load() -> ct.CDLL:
    """Load the environment path, or the repository release library, and bind its ABI."""
    filename = {
        "darwin": "libricemath_units_glue_capi.dylib",
        "win32": "ricemath_units_glue_capi.dll",
    }.get(sys.platform, "libricemath_units_glue_capi.so")
    default = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    selected = os.environ.get("RICEMATH_UNITS_GLUE_LIB")
    try:
        library = ct.CDLL(str(Path(selected).resolve() if selected else default))
    except OSError as error:
        message = f"RICEMATH_UNITS_GLUE_LIB={selected!r}; repository library={default}: {error}"
        raise LibraryNotFoundError(message) from error
    for name, args, result in PROTOTYPES:
        function = getattr(library, "rm_unitsglue_" + name)
        function.argtypes, function.restype = args, result
    return library


LIB = load()
