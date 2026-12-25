# Copyright (c) 2026 Kevin J. Rice
"""Build typed value records and named operations from the C prototype table."""

import ctypes as ct
import inspect
from dataclasses import dataclass
from functools import update_wrapper
from types import SimpleNamespace
from typing import TYPE_CHECKING, cast

from . import _native as native
from ._errors import check

if TYPE_CHECKING:
    from collections.abc import Callable

EXPORTS = {}
for _name in ("Rational", "Conversion", "Unit", "Prefix", "Argument"):
    if _name == "Unit":
        _ctype = native.PROTOTYPES[0][1][0]._type_
    elif _name in {"Prefix", "Argument"}:
        _index = 22 if _name == "Prefix" else 30
        _ctype = native.PROTOTYPES[_index][1][-2]._type_
    else:
        _ctype = getattr(native, _name)
    _annotations = {field[0]: object for field in _ctype._fields_}
    _namespace = {"__module__": __package__, "__annotations__": _annotations}
    EXPORTS[_name] = dataclass(frozen=True)(type(_name, (), _namespace))
_PARAMETERS = (
    "product:a b|quotient:a b|power:u k|root:u n|factor_value:u|conversion:from_ to|"
    "convert:value from_ to|convert_exact:value from_ to|format_base:d buf|symbol_of:u|"
    "find_unit:symbol|find_prefix:symbol|parse_unit:text|convert_text:value from_ to|"
    "arguments:krate function variant|find_argument:krate function variant name|"
    "check_argument:argument unit"
)


def _encode(value: object, kind: type) -> object:
    if kind is native.I128:
        return kind(cast("int", value) & ((1 << 64) - 1), cast("int", value) >> 64)
    if kind.__name__ == "Text":
        text = cast("str", value).encode()
        return kind(ct.cast(ct.c_char_p(text), kind._fields_[0][1]), len(text))
    if issubclass(kind, ct.Structure):
        return kind(*(_encode(getattr(value, f[0]), f[1]) for f in kind._fields_))
    return kind(*cast("tuple[int, ...]", value)) if issubclass(kind, ct.Array) else value


encode = _encode


def _decode(value: object) -> object:
    if isinstance(value, native.I128):
        return sum(getattr(value, n) << shift for n, shift in (("hi", 64), ("lo", 0)))
    if isinstance(value, ct.Structure):
        if type(value).__name__ == "Text":
            return ct.string_at(value.ptr, value.len).decode()
        return EXPORTS[type(value).__name__.removesuffix("_f32")](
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
        values = list(bound.arguments.values())
        inputs, kinds = [], iter(function.argtypes[:-2])
        buffer = None
        if name.removesuffix("_f32") == "format_base":
            d, buf = values
            buffer = (ct.c_uint8 * len(buf)).from_buffer(buf)
            inputs = [_encode(d, next(kinds)._type_), buffer, len(buf)]
        else:
            for value in values:
                kind = next(kinds)
                if kind is ct.c_char_p:
                    text = value.encode()
                    inputs.extend((text, len(text)))
                    next(kinds)
                else:
                    inputs.append(
                        _encode(value, kind._type_) if hasattr(kind, "contents") else value,
                    )
        out, detail = function.argtypes[-2]._type_(), native.Detail()
        if name.removesuffix("_f32") == "arguments":
            capacity = 1
            while True:
                buffer = (function.argtypes[-4]._type_ * capacity)()
                code = function(*inputs, buffer, capacity, ct.byref(out), ct.byref(detail))
                if code & 255 != 1 or detail.field != b"buf_cap":
                    check(code, detail)
                    return tuple(_decode(row) for row in buffer[: out.value])
                capacity *= 2
        check(function(*inputs, ct.byref(out), ct.byref(detail)), detail)
        if buffer is not None:
            return bytes(buffer[: out.value]).decode()
        return _decode(out) if isinstance(out, ct.Structure) else out.value

    doc = f"Call the C {name} operation ({parameters})."
    template = SimpleNamespace(__name__=name, __qualname__=name, __doc__=doc)
    # update_wrapper copies the template __dict__, so __signature__ lands in the operation __dict__.
    vars(template)["__signature__"] = signature
    return update_wrapper(operation, cast("Callable[..., object]", template))


for _name, _parameters in (row.split(":") for row in _PARAMETERS.split("|")):
    for _suffix in ("", "_f32"):
        EXPORTS[_name + _suffix] = _factory(_name + _suffix, _parameters)
