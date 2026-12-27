"""Checks that each wheel in a folder carries the licence files of the repository root.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER

Each .whl file must hold `*.dist-info/licenses/<name>` for LICENSE-MIT, LICENSE-APACHE and NOTICE,
and each file must equal the root file. Line ends are compared as LF,
because Windows can change them.
Exits 1 with a message for the first problem; exits 0 when every wheel passes.
"""

import re
import sys
import zipfile
from pathlib import Path

LICENCE_FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")
ROOT = Path(__file__).resolve().parents[2]
DIST_INFO_PATH = re.compile(r"^[^/]+\.dist-info/licenses/([^/]+)$")


def normalise(data: bytes) -> bytes:
    """Return the bytes with CRLF line ends changed to LF."""
    return data.replace(b"\r\n", b"\n")


def problems(wheel: Path, root: Path = ROOT) -> list[str]:
    """Return one message per licence file that is missing, duplicated or different."""
    found: list[str] = []
    with zipfile.ZipFile(wheel) as z:
        names = z.namelist()
        for name in LICENCE_FILES:
            hits = [n for n in names if (m := DIST_INFO_PATH.match(n)) and m.group(1) == name]
            if len(hits) != 1:
                found.append(
                    f"{wheel.name}: {len(hits)} copies of {name} "
                    "in *.dist-info/licenses/, expected 1"
                )
                continue
            if normalise(z.read(hits[0])) != normalise((root / name).read_bytes()):
                found.append(f"{wheel.name}: {name} differs from the root file")
    return found


def main(argv: list[str]) -> int:
    """Check every wheel in FOLDER; return the process exit code."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    folder = Path(argv[1])
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences.py: no .whl file in {folder}", file=sys.stderr)
        return 1
    bad: list[str] = []
    for wheel in wheels:
        bad.extend(problems(wheel))
    for line in bad:
        print(line, file=sys.stderr)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
