# Copyright (c) 2026 Kevin J. Rice
"""Mirror the C ABI and load the caller-selected shared library."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The selected C library could not be loaded."""


_TYPES = dict(
    zip(
        "i Q q d f s t b".split(),
        (
            ct.c_int32,
            ct.c_uint64,
            ct.c_int64,
            ct.c_double,
            ct.c_float,
            ct.c_size_t,
            ct.c_char_p,
            ct.c_uint8,
        ),
        strict=True,
    )
)
_TYPES.update(i7=ct.c_int32 * 7, c32=ct.c_char * 32, c128=ct.c_char * 128, u=ct.c_uint32)


def _kind(token: str) -> type:
    return ct.POINTER(_TYPES[token[1:]]) if token.startswith("*") else _TYPES[token]


def _struct(name: str, fields: str) -> type:
    kind = type(
        name,
        (ct.Structure,),
        {"_fields_": [(n, _kind(t)) for n, t in (item.split(":") for item in fields.split())]},
    )
    _TYPES[name] = kind
    return kind


I128 = _struct("I128", "lo:Q hi:q")
Rational = _struct("Rational", "num:I128 den:I128")
Conversion = _struct("Conversion", "ratio:Rational pi:i zero:Rational")
Text = _struct("Text", "ptr:*b len:s")
Prefix = _struct("Prefix", "symbol:Text name:Text exponent:i")
Detail = _struct(
    "Detail",
    "code:i set:u expected:Q found:Q index:Q expected_value:d found_value:d field:c32 reason:c128",
)
PROTOTYPES = []
for suffix, scalar in [("", "d"), ("_f32", "f")]:
    _TYPES["U"] = _struct(
        "Unit" + suffix,
        "exponents:i7 pi:i factor_num:I128 factor_den:I128 "
        "offset_num:I128 offset_den:I128 value:" + scalar,
    )
    _TYPES["F"] = _TYPES[scalar]
    _TYPES["A"] = _struct(
        "Argument" + suffix,
        "krate:Text function:Text variant:Text name:Text stated:Text expression:Text role:i unit:U",
    )
    for name, signature in [
        ("product", "*U *U *U"),
        ("quotient", "*U *U *U"),
        ("power", "*U i *U"),
        ("root", "*U i *U"),
        ("factor_value", "*U *F"),
        ("conversion", "*U *U *Conversion"),
        ("convert", "F *U *U *F"),
        ("convert_exact", "*Rational *U *U *Rational"),
        ("format_base", "*i7 *b s *s"),
        ("symbol_of", "*U *Text"),
        ("find_unit", "t s *U"),
        ("find_prefix", "t s *Prefix"),
        ("parse_unit", "t s *U"),
        ("convert_text", "F t s t s *F"),
        ("arguments", "t s t s t s *A s *s"),
        ("find_argument", "t s t s t s t s *A"),
        ("check_argument", "*A *U *Conversion"),
    ]:
        PROTOTYPES.append(
            (name + suffix, [_kind(t) for t in (signature + " *Detail").split()], ct.c_int32)
        )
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
