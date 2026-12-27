"""The LibreOffice Calc add-in component: each method calls bridge.call with its method name."""

from __future__ import annotations

import importlib
import sys
from pathlib import Path
from typing import TYPE_CHECKING, Any

if TYPE_CHECKING:
    from collections.abc import Callable

import unohelper

sys.path.insert(0, str(Path(__file__).absolute().parent))
bridge = importlib.import_module("bridge")
unitsglue_table = importlib.import_module("unitsglue_table")
uno = importlib.import_module("uno")
XUnitsGlue: Any
try:
    XUnitsGlue = uno.getClass("com.ricemath.unitsglue.XUnitsGlue")
except uno.getClass(
    "com.sun.star.uno.RuntimeException"
):  # the type is not yet registered while unopkg reads the component
    XUnitsGlue = object


def _tuples(value: object) -> object:
    """Return nested lists as nested tuples: Calc reads an array as a tuple of row tuples."""
    return tuple(_tuples(v) for v in value) if isinstance(value, (list, tuple)) else value


class AddIn(unohelper.Base, XUnitsGlue):
    """The add-in object that Calc creates."""

    def __init__(self, ctx: object) -> None:
        """Store the component context supplied by LibreOffice."""
        self.ctx = ctx


def _method(name: str, matrix: object) -> Callable[..., object]:
    def run(self: AddIn, *args: object) -> object:
        del self
        result = _tuples(bridge.call(name, *args))
        if matrix and not isinstance(result, tuple):
            return ((result,),)  # an error text in the cell of a function that returns an array
        return result

    run.__name__ = name
    return run


for _f in unitsglue_table.FUNCTIONS:
    setattr(AddIn, _f[1], _method(_f[1], _f[4] == "matrix"))

IMPLEMENTATION_HELPER = unohelper.ImplementationHelper()
# The Python component loader requires this exact module attribute name.
globals()["g_ImplementationHelper"] = IMPLEMENTATION_HELPER
IMPLEMENTATION_HELPER.addImplementation(
    AddIn,
    unitsglue_table.IMPLEMENTATION,
    ("com.sun.star.sheet.AddIn", unitsglue_table.IMPLEMENTATION),
)
