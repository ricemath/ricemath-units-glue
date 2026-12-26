# Copyright (c) 2026 Kevin J. Rice
"""Mirror the C ABI and load the caller-selected shared library."""

import ctypes as ct
import importlib.util
import os
import sys
from itertools import chain
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The selected C library could not be loaded."""


_SCALARS = "int32 uint64 int64 double float size_t char_p uint8"
_TYPES = dict(zip("iQqdfstb", (getattr(ct, "c_" + n) for n in _SCALARS.split()), strict=True))
_TYPES.update(i7=ct.c_int32 * 7, c32=ct.c_char * 32, c128=ct.c_char * 128, u=ct.c_uint32)


def _kind(token: str) -> type:
    return ct.POINTER(_TYPES[token[1:]]) if token.startswith("*") else _TYPES[token]


def _struct(name: str, fields: str) -> type:
    members = [(n, _kind(t)) for n, t in (item.split(":") for item in fields.split())]
    kind = type(name, (ct.Structure,), {"_fields_": members})
    _TYPES[name] = kind
    return kind


I128 = _struct("I128", "lo:Q hi:q")
Rational = _struct("Rational", "num:I128 den:I128")
Conversion = _struct("Conversion", "ratio:Rational pi:i zero:Rational")
_struct("Text", "ptr:*b len:s")
_struct("Prefix", "symbol:Text name:Text exponent:i")
_D = "code:i set:u expected:Q found:Q index:Q expected_value:d found_value:d field:c32 reason:c128"
Detail = _struct("Detail", _D)
PROTOTYPES = []
_UNIT = "exponents:i7 pi:i factor_num:I128 factor_den:I128 offset_num:I128 offset_den:I128 value:"
_ARG = "krate:Text function:Text variant:Text name:Text stated:Text expression:Text role:i unit:U"
for suffix, scalar in (("", "d"), ("_f32", "f")):
    _TYPES["U"] = _struct("Unit" + suffix, _UNIT + scalar)
    _TYPES["F"] = _TYPES[scalar]
    _TYPES["A"] = _struct("Argument" + suffix, _ARG)
    signatures = """product:*U *U *U|quotient:*U *U *U|power:*U i *U|root:*U i *U
factor_value:*U *F|conversion:*U *U *Conversion|convert:F *U *U *F
convert_exact:*Rational *U *U *Rational|format_base:*i7 *b s *s|symbol_of:*U *Text
find_unit:t s *U|find_prefix:t s *Prefix|parse_unit:t s *U|convert_text:F t s t s *F
arguments:t s t s t s *A s *s|find_argument:t s t s t s t s *A
check_argument:*A *U *Conversion"""
    for entry in signatures.replace("\n", "|").split("|"):
        name, signature = entry.split(":")
        PROTOTYPES.append(
            (name + suffix, [_kind(t) for t in (signature + " *Detail").split()], ct.c_int32),
        )
PROTOTYPES = list(chain.from_iterable(zip(PROTOTYPES[:17], PROTOTYPES[17:], strict=True)))
PROTOTYPES += [
    ("error_kind", [ct.c_int32], ct.c_int32),
    ("error_kind_name", [ct.c_int32], ct.c_char_p),
    ("version", [], ct.c_char_p),
]


def load() -> ct.CDLL:
    """Load the environment path, the installed wheel library or the repository release library.

    An explicit `RICEMATH_UNITS_GLUE_LIB` takes precedence and is not replaced by a fallback.
    Without it, the library in `_lib/` next to this module (installed wheel) is used when it
    exists, else the repository `target/release/` library when it exists, else the file of the
    compiled module `_native_pyo3` (source package install), found without an import.
    """
    extension = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    filename = ("" if sys.platform == "win32" else "lib") + "ricemath_units_glue_capi" + extension
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    default = here.parents[1] / "target" / "release" / filename
    selected = os.environ.get("RICEMATH_UNITS_GLUE_LIB")
    spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    module_file = Path(spec.origin) if spec is not None and spec.origin else None
    fallback = next((p for p in (bundled, default) if p.is_file()), module_file or default)
    path = Path(selected).resolve() if selected else fallback
    try:
        library = ct.CDLL(str(path))
    except OSError as error:
        message = (
            f"RICEMATH_UNITS_GLUE_LIB={selected!r}; wheel library={bundled}; "
            f"repository library={default}; module file={module_file}: {error}"
        )
        raise LibraryNotFoundError(message) from error
    for name, args, result in PROTOTYPES:
        symbol = "rm_unitsglue_" + name
        setattr(library, symbol, ct.CFUNCTYPE(result, *args)((symbol, library)))
    _bulk_prototypes(library)
    return library


def _bulk_prototypes(library: ct.CDLL) -> None:
    """Set the prototypes of the bulk functions (they have no detail argument)."""
    void = ct.c_void_p
    table = (
        ("call_batch", [ct.c_uint32, ct.c_size_t, void, void, void, void], ct.c_int32),
        ("bulk_find", [ct.c_char_p, ct.c_size_t], ct.c_int32),
        ("bulk_shape", [ct.c_uint32], ct.c_int32),
        ("summary_init", [void], ct.c_int32),
        ("summary_count", [void], ct.c_uint64),
        ("summary_failed", [void], ct.c_uint64),
        ("summary_mean", [void, void], ct.c_int32),
        ("summary_std_dev", [void, void], ct.c_int32),
        ("summary_min", [void, void, void], ct.c_int32),
        ("summary_max", [void, void, void], ct.c_int32),
        ("stats_merge", [void, void], ct.c_int32),
        (
            "call_batch_stats",
            [ct.c_uint32, ct.c_size_t, ct.c_uint64, void, void, void, void, void],
            ct.c_int32,
        ),
    )
    for name, args, result in table:
        symbol = "rm_unitsglue_" + name
        setattr(library, symbol, ct.CFUNCTYPE(result, *args)((symbol, library)))


LIB = load()
