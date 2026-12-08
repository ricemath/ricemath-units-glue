# Copyright (c) 2026 Kevin J. Rice
"""The pyo3 exception classes and mapping equal those of the ctypes layer (_errors.py)."""

import pytest
from pyrmathunitsglue import _errors
from pyrmathunitsglue import _native_pyo3 as native
from pyrmathunitsglue._native import Detail

FIELDS = ("status", "kind", "kind_name", "name", "reason", "position")
OPTIONAL = ("expected", "found", "index", "expected_value", "found_value")
INDEX_BIT = 4


def test_native_module_imports() -> None:
    """Given the built module, the import succeeds and the module name is the package path."""
    assert native.__name__ == "pyrmathunitsglue._native_pyo3"


def test_exception_classes_match() -> None:
    """Given both layers, each class has the same name, bases and status number."""
    assert set(native.ERRORS) == set(_errors.ERRORS)
    for kind, cls in _errors.ERRORS.items():
        other = native.ERRORS[kind]
        assert other.__name__ == cls.__name__
        assert other.__doc__ == cls.__doc__
        assert [b.__name__ for b in other.__bases__] == [b.__name__ for b in cls.__bases__]
        assert other.__bases__[0] is native.UnitsGlueError
        assert other.__bases__[1] is cls.__bases__[1]
        assert getattr(native, cls.__name__) is other
    assert native.UnitsGlueError.__bases__ == (Exception,)
    assert set(native.EXPORTS) == set(_errors.EXPORTS)
    assert {m.name: m.value for m in native.ErrorKind} == {
        m.name: m.value for m in _errors.ErrorKind
    }


def _ctypes_error(status: int, name: str, reason: str, index: int | None) -> Exception:
    detail = Detail()
    detail.field, detail.reason = name.encode(), reason.encode()
    if index is not None:
        detail.set, detail.index = INDEX_BIT, index
    with pytest.raises(_errors.UnitsGlueError) as caught:
        _errors.check(status, detail)
    return caught.value


# (kind, position, index, expected status, field, reason, index set): the C layer writes the
# field only for an InvalidInput error with a known position, and an index for a byte position.
CASES = (
    (1, None, 0, 1, "", "test reason", None),
    (1, 2, 0, 1 + 256 * 3, "value", "test reason", None),
    (2, None, 5, 2, "", "test reason", 5),
    (3, None, 0, 3, "", "", 0),
    (4, None, 7, 4, "", "", 7),
    (5, 3, 1, 5, "", "", 1),
    (6, None, 0, 6, "", "", None),
    (7, None, 0, 7, "", "test reason", None),
)


@pytest.mark.parametrize("case", CASES)
def test_status_maps_to_the_same_class(case: tuple) -> None:
    """Given a C status, pyo3 raises the ctypes class with the same message and fields."""
    kind, position, index, status, name, reason, set_index = case
    expected = _ctypes_error(status, name, reason, set_index)
    with pytest.raises(native.UnitsGlueError) as caught:
        native.raise_sample(kind, position, index)
    got = caught.value
    assert type(got).__name__ == type(expected).__name__
    assert type(got) is native.ERRORS[kind]
    assert str(got) == str(expected)
    for field in FIELDS:
        assert getattr(got, field) == getattr(expected, field), field
    for field in OPTIONAL:
        assert hasattr(got, field) == hasattr(expected, field), field
        if hasattr(expected, field):
            assert getattr(got, field) == getattr(expected, field), field


def test_no_sample_for_other_kinds() -> None:
    """Given a kind with no core error (0, 8, 9, 10), the hook raises a plain ValueError."""
    for kind in (0, 8, 9, 10):
        with pytest.raises(ValueError, match="no sample error") as caught:
            native.raise_sample(kind)
        assert not isinstance(caught.value, native.UnitsGlueError)
