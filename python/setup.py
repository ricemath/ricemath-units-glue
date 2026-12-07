# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and put it into the platform wheel of pyrmunitsglue."""

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
CRATE = "ricemath-units-glue-capi"
STEM = "ricemath_units_glue_capi"


def library_name() -> str:
    """Return the file name of the shared C library on this platform."""
    if sys.platform == "win32":
        return STEM + ".dll"
    if sys.platform == "darwin":
        return "lib" + STEM + ".dylib"
    return "lib" + STEM + ".so"


def release_folder() -> Path:
    """Return the cargo release folder, honouring CARGO_BUILD_TARGET."""
    target = os.environ.get("CARGO_BUILD_TARGET")
    base = ROOT / "target"
    return base / target / "release" if target else base / "release"


class BuildWithLibrary(build_py):
    """Build the C library with cargo and copy it into the build copy of the package."""

    def run(self) -> None:
        """Run cargo, the standard build, then copy the library into pyrmunitsglue/_lib/."""
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is not on PATH: it is needed to build the C library"
            raise RuntimeError(message)
        command = [cargo, "build", "--release", "--locked", "-p", CRATE]
        subprocess.run(command, cwd=ROOT, check=True)  # noqa: S603
        super().run()
        source = release_folder() / library_name()
        destination = Path(self.build_lib) / "pyrmunitsglue" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / library_name())


class PlatformDistribution(Distribution):
    """Mark the distribution as platform specific, so the wheel tag is never -any."""

    def has_ext_modules(self) -> bool:
        """Return True: the wheel holds a native library."""
        return True


for licence in ("LICENSE-MIT", "LICENSE-APACHE"):
    shutil.copyfile(ROOT / licence, HERE / licence)

setup(cmdclass={"build_py": BuildWithLibrary}, distclass=PlatformDistribution)
