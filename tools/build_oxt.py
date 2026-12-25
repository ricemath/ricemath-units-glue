"""Build the LibreOffice extension (.oxt) with fixed times, so two builds are equal.

Usage: build_oxt.py OUT.oxt [--lib PLATFORM=FILE ...]. A platform with no library is named.
"""

import re
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "libreoffice"
PLATFORMS = ("linux-x86_64", "linux-arm64", "macos-x86_64", "macos-arm64", "windows-x86_64")
NAMES = {
    "linux": "libricemath_units_glue_capi.so",
    "macos": "libricemath_units_glue_capi.dylib",
    "windows": "ricemath_units_glue_capi.dll",
}
FIXED_TIME = (1980, 1, 1, 0, 0, 0)
IDENTIFIER = "com.ricemath.unitsglue"
MANIFEST = """<?xml version="1.0" encoding="UTF-8"?>
<manifest:manifest xmlns:manifest="http://openoffice.org/2001/manifest">
 <manifest:file-entry manifest:full-path="XAddIn.idl"
   manifest:media-type="application/vnd.sun.star.uno-typelibrary;type=RDB"/>
 <manifest:file-entry manifest:full-path="addin.py"
   manifest:media-type="application/vnd.sun.star.uno-component;type=Python"/>
 <manifest:file-entry manifest:full-path="addin.xcu"
   manifest:media-type="application/vnd.sun.star.configuration-data"/>
</manifest:manifest>
"""
DESCRIPTION = """<?xml version="1.0" encoding="UTF-8"?>
<description xmlns="http://openoffice.org/extensions/description/2006" xmlns:xlink="http://www.w3.org/1999/xlink">
 <identifier value="{identifier}"/>
 <version value="{version}"/>
 <display-name><name lang="en">unitsglue: unit conversion</name></display-name>
</description>
"""


def version() -> str:
    """Return the package version of Cargo.toml."""
    text = (ROOT / "Cargo.toml").read_text("utf-8")
    found = re.search(r'^version = "([^"]+)"', text, re.MULTILINE)
    if found is None:
        message = "Cargo.toml has no version"
        raise SystemExit(message)
    return found.group(1)


def entries(libs: dict[str, Path]) -> dict[str, bytes]:
    """Return the archive name and bytes of each file."""
    files = {
        "META-INF/manifest.xml": MANIFEST.encode(),
        "description.xml": DESCRIPTION.format(identifier=IDENTIFIER, version=version()).encode(),
        "XAddIn.idl": (SRC / "generated" / "XAddIn.idl").read_bytes(),
        "addin.xcu": (SRC / "generated" / "addin.xcu").read_bytes(),
        "unitsglue_table.py": (SRC / "generated" / "unitsglue_table.py").read_bytes(),
        "addin.py": (SRC / "addin.py").read_bytes(),
        "bridge.py": (SRC / "bridge.py").read_bytes(),
    }
    for key, path in libs.items():
        files[f"lib/{key}/{NAMES[key.split('-')[0]]}"] = path.read_bytes()
    return files


def build(out: Path, libs: dict[str, Path]) -> list[str]:
    """Write the archive and return the platforms that have no library."""
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED) as z:
        for name, data in sorted(entries(libs).items()):
            info = zipfile.ZipInfo(name, FIXED_TIME)
            attrs = (
                ("compress_type", zipfile.ZIP_DEFLATED),
                ("external_attr", 0o644 << 16),
                ("create_system", 3),
            )
            for key, value in attrs:
                setattr(info, key, value)
            z.writestr(info, data)
    return [p for p in PLATFORMS if p not in libs]


def main(argv: list[str]) -> int:
    """Parse the arguments and build."""
    if not argv or argv[0].startswith("-"):
        print(__doc__, file=sys.stderr)
        return 2
    libs: dict[str, Path] = {}
    rest = argv[1:]
    while rest:
        if rest[0] != "--lib" or len(rest) < 2 or "=" not in rest[1]:
            print("bad argument: " + rest[0], file=sys.stderr)
            return 2
        key, _, path = rest[1].partition("=")
        if key not in PLATFORMS or not Path(path).is_file():
            print(f"bad library: {rest[1]}", file=sys.stderr)
            return 2
        libs[key] = Path(path)
        rest = rest[2:]
    missing = build(Path(argv[0]), libs)
    if missing:
        print("platforms with no library: " + ", ".join(missing), file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
