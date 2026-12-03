# Copyright (c) 2026 Kevin J. Rice
"""Build typed value records and named operations from the C prototype table."""

import ctypes as ct
import inspect
from dataclasses import make_dataclass
from typing import cast

from . import _native as native
from ._errors import check

_RECORDS = {}
for _name in ("Rational", "Conversion", "Unit"):
    _ctype = native.PROTOTYPES[0][1][0]._type_ if _name == "Unit" else getattr(native, _name)
    _RECORDS[_name] = make_dataclass(
        _name,
        [(field[0], object) for field in _ctype._fields_],
        frozen=True,
    )
    _RECORDS[_name].__module__ = __package__
EXPORTS = _RECORDS.copy()
_PARAMETERS = (
    "product:a b|quotient:a b|power:u k|root:u n|factor_value:u|conversion:from_ to|"
    "convert:value from_ to|convert_exact:value from_ to"
)
FUNCTIONS = [tuple(row.split(":")) for row in _PARAMETERS.split("|")]


def _encode(value: object, kind: type) -> object:
    if kind is native.I128:
        return kind(cast("int", value) & ((1 << 64) - 1), cast("int", value) >> 64)
    if issubclass(kind, ct.Structure):
        return kind(*(_encode(getattr(value, f[0]), f[1]) for f in kind._fields_))
    return kind(*cast("tuple[int, ...]", value)) if issubclass(kind, ct.Array) else value


def _decode(value: object) -> object:
    if isinstance(value, native.I128):
        return sum(getattr(value, n) << shift for n, shift in (("hi", 64), ("lo", 0)))
    if isinstance(value, ct.Structure):
        return _RECORDS[type(value).__name__.removesuffix("_f32")](
            *(_decode(getattr(value, f[0])) for f in value._fields_),
        )
    return tuple(value) if isinstance(value, ct.Array) else value


def _factory(name: str, parameters: str) -> object:
    function = getattr(native.LIB, "rm_unitsglue_" + name)
    signature = inspect.Signature(
        [inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD) for n in parameters.split()],
    )

    def operation(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        inputs = [
            _encode(v, t._type_) if hasattr(t, "contents") else v
            for v, t in zip(bound.arguments.values(), function.argtypes[:-2], strict=True)
        ]
        out, detail = function.argtypes[-2]._type_(), native.Detail()
        check(function(*inputs, ct.byref(out), ct.byref(detail)), detail)
        return _decode(out) if isinstance(out, ct.Structure) else out.value

    operation.__name__, operation.__doc__ = name, f"Call the C {name} operation ({parameters})."
    operation.__signature__ = signature
    operation.__annotations__ = dict.fromkeys([*parameters.split(), "return"], object)
    return operation


for _name, _parameters in FUNCTIONS:
    for _suffix in ("", "_f32"):
        EXPORTS[_name + _suffix] = _factory(_name + _suffix, _parameters)
