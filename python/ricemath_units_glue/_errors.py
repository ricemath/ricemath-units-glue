# Copyright (c) 2026 Kevin J. Rice
"""Translate caller-owned C error details into independent Python exceptions."""

from enum import IntEnum

from ._native import LIB, Detail

_KIND_NAMES = (
    "Ok InvalidInput Syntax UnknownUnit PrefixNotAllowed AffineInCompound "
    "DimensionMismatch NoValue NullPointer Panic UnknownError"
)
_NAMES = _KIND_NAMES.split()
ErrorKind = IntEnum("ErrorKind", {name: kind for kind, name in enumerate(_NAMES)})


class UnitsGlueError(Exception):
    """A C failure, including parameter position and only the marked numeric details."""

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy details before the next call can occur."""
        self.status, kind = status, status & 255
        self.kind = ErrorKind(kind) if kind <= ErrorKind.UnknownError else kind
        self.kind_name = LIB.rm_unitsglue_error_kind_name(status).decode()
        self.name, self.reason = detail.field.decode(), detail.reason.decode()
        self.position = (status >> 8) - 1 if status >> 8 else None
        for bit, name in enumerate(("expected", "found", "index", "expected_value", "found_value")):
            if detail.set & (1 << bit):
                setattr(self, name, getattr(detail, name))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


ERRORS = {
    kind: type(
        ("UnitSyntax" if name == "Syntax" else name) + "Error",
        (UnitsGlueError, ArithmeticError if kind == ErrorKind.NoValue else ValueError),
        {"__module__": __name__, "__doc__": f"C error kind {kind}: {name}."},
    )
    for kind, name in enumerate(_NAMES)
    if kind
}
EXPORTS = {"UnitsGlueError": UnitsGlueError, "ErrorKind": ErrorKind}
EXPORTS.update({cls.__name__: cls for cls in ERRORS.values()})
globals().update(EXPORTS)


def check(code: int, detail: Detail) -> None:
    """Raise the matching exception when the C status is nonzero."""
    if code:
        raise ERRORS.get(code & 255, ERRORS[10])(code, detail)
