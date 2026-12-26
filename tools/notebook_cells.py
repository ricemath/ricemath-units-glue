"""Shared cell runner for tools/gen_notebook.py and tools/check_notebook.py. Standard library only."""

import ast
import code
import contextlib
import io
import sys


def split_last_expression(tree):
    """Remove and return the last expression statement of a cell, or None."""
    last_stmt = tree.body[-1] if tree.body else None
    if isinstance(last_stmt, ast.Expr):
        tree.body.pop()
        return last_stmt
    return None


def _run_or_raise(interpreter, compiled):
    """Run compiled code; a failing cell raises RuntimeError with its traceback text."""
    err = io.StringIO()
    with contextlib.redirect_stderr(err):
        interpreter.runcode(compiled)
    if err.getvalue():
        raise RuntimeError(err.getvalue().strip())


def run_cell(lines, namespace):
    """Run one code cell in the namespace; return the printed text and the repr of the last expression.

    Lines that start with % are left out. Errors propagate to the caller.
    """
    source = "\n".join(line for line in lines if not line.startswith("%")) + "\n"
    tree = ast.parse(source)
    last = split_last_expression(tree)
    out = io.StringIO()
    interpreter = code.InteractiveInterpreter(namespace)
    shown: list[object] = []
    old_hook = sys.displayhook
    sys.displayhook = shown.append
    try:
        with contextlib.redirect_stdout(out):
            _run_or_raise(interpreter, compile(tree, "<cell>", "exec"))
            if last is not None:
                _run_or_raise(
                    interpreter,
                    compile(ast.Interactive(body=[last]), "<cell>", "single"),
                )
    finally:
        sys.displayhook = old_hook
    value = shown[-1] if shown else None
    return out.getvalue(), None if value is None else repr(value)
