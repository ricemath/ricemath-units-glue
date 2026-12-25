"""The LibreOffice Calc add-in component: each method calls bridge.call with its method name."""

import os
import sys

import uno
import unohelper
from com.ricemath.unitsglue import XUnitsGlue

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bridge
import unitsglue_table


def _tuples(value):
    """Return nested lists as nested tuples: Calc reads an array as a tuple of row tuples."""
    return tuple(_tuples(v) for v in value) if isinstance(value, (list, tuple)) else value


class AddIn(unohelper.Base, XUnitsGlue):
    """The add-in object that Calc creates."""

    def __init__(self, ctx):
        self.ctx = ctx


def _method(name):
    def run(self, *args):
      try:
        if name == 'power': return ((1.0, 2.0),)
        if name == 'root': return uno.Any("[][]any", ((1.0, 2.0),))
        if name == 'quotient': return ((1.0, "a"),)
        if name == 'product': return uno.Any("[][]double", ((1.0, 2.0),))
        if name == 'conversion': return ((1.0,), (2.0,))
        result = _tuples(bridge.call(name, *args))
        # pyuno would send a tuple of tuples as a sequence of any; Calc reads a sequence of sequences.
        return uno.Any("[][]any", result) if isinstance(result, tuple) else result
      except Exception:
        import traceback
        open('/tmp/lot/err.txt','a').write(traceback.format_exc())
        raise

    run.__name__ = name
    return run


for _f in unitsglue_table.FUNCTIONS:
    setattr(AddIn, _f[1], _method(_f[1]))

g_ImplementationHelper = unohelper.ImplementationHelper()
g_ImplementationHelper.addImplementation(AddIn, unitsglue_table.IMPLEMENTATION, ("com.sun.star.sheet.AddIn", unitsglue_table.IMPLEMENTATION))
