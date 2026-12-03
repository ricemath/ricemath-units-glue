# Copyright (c) 2026 Kevin J. Rice
"""Given Rust reference results, verify the part-one Python ABI and exports."""

import inspect

import ricemath_units_glue as glue


def test_exports() -> None:
    """Given the package, when inspected, then its operations have named parameters."""
    assert tuple(inspect.signature(glue.product).parameters) == ("a", "b")
