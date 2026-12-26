"""Shared cell runner for tools/gen_notebook.py and tools/check_notebook.py. Standard library only."""

import ast
import code
import contextlib
import io


def split_last_expression(tree):
    """Remove and return the last expression statement of a cell, or None."""
    last_stmt = tree.body[-1] if tree.body else None
    if isinstance(last_stmt, ast.Expr):
        tree.body.pop()
        return ast.Expression(last_stmt.value)
    return None


class _CellRunner(code.InteractiveInterpreter):
    """Run compiled code in a namespace; a failing cell raises to the caller instead of printing."""

    def showtraceback(self, *args, **kwargs):
        raise  # re-raise the error that runcode is handling


def run_cell(lines, namespace):
    """Run one code cell in the namespace; return the printed text and the repr of the last expression.

    Lines that start with % are left out. Errors propagate to the caller.
    """
    source = "\n".join(line for line in lines if not line.startswith("%")) + "\n"
    tree = ast.parse(source)
    last = split_last_expression(tree)
    out = io.StringIO()
    runner = _CellRunner(namespace)
    with contextlib.redirect_stdout(out):
        runner.runcode(compile(tree, "<cell>", "exec"))
        value = eval(compile(last, "<cell>", "eval"), namespace) if last is not None else None
    return out.getvalue(), None if value is None else repr(value)
