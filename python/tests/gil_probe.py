# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as JSON."""

import importlib
import json
import sys


def gil_state() -> bool:
    """Return True when the interpreter runs with the GIL."""
    return getattr(sys, "_is_gil_enabled", lambda: True)()


def same_state(*, before: bool, after: bool, free_threaded: bool) -> bool:
    """Tell whether the import left the GIL as it was; a free-threaded build must have none."""
    return before == after and (not free_threaded or not before)


def main() -> None:
    """Read the state, import the package, read the state again."""
    before = gil_state()
    importlib.import_module("pyrmathunitsglue")
    print(json.dumps([before, gil_state()]))


if __name__ == "__main__":
    main()
