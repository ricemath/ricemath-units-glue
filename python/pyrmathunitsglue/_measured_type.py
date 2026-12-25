# Copyright (c) 2026 Kevin J. Rice
"""The measured value record and the test that finds one (no native library needed)."""

from dataclasses import dataclass
from typing import Protocol


class HasMeasure(Protocol):
    """Anything with `nominal` and `std_dev`."""

    nominal: float
    std_dev: float


@dataclass(frozen=True)
class Measured:
    """A value with its standard deviation, in the unit of the value."""

    nominal: float
    std_dev: float
