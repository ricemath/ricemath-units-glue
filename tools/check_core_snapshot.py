"""Check the checked copy of the shared number crate against its SNAPSHOT file.

Usage: python3 -I tools/check_core_snapshot.py [folder]
       python3 -I tools/check_core_snapshot.py --self-test

The folder defaults to vendor/generated/num-core. Each `file <sha256> <path>` line of SNAPSHOT
must match one regular file. A missing, extra, changed or linked file fails the check and the
message names the file. The self-test makes copies below target/ and needs no other file.
"""
import hashlib
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def listed(folder: Path) -> dict[str, str]:
    """Return the {path: sha256} map of the `file` lines of SNAPSHOT."""
    out = {}
    for line in (folder / "SNAPSHOT").read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            out[parts[2]] = parts[1]
    return out


def check(folder: Path | str) -> list[str]:
    """Return the list of errors of one folder."""
    folder = Path(folder)
    if not (folder / "SNAPSHOT").is_file():
        return [f"{folder}/SNAPSHOT: missing"]
    want = listed(folder)
    errors = []
    for rel, digest in sorted(want.items()):
        path = folder / rel
        if path.is_symlink() or not path.is_file():
            errors.append(f"{rel}: missing or not a regular file")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            errors.append(f"{rel}: sha256 differs from SNAPSHOT")
    for path in sorted(folder.rglob("*")):
        rel = path.relative_to(folder).as_posix()
        if path.is_symlink():
            errors.append(f"{rel}: link")
        elif path.is_file() and rel != "SNAPSHOT" and rel not in want:
            errors.append(f"{rel}: not listed in SNAPSHOT")
    return errors


def self_test() -> int:
    """Check that each kind of damage to a copy is found and named."""
    work = ROOT / "target" / "core-snapshot-selftest"
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    copy = work / "copy"
    shutil.copytree(DEFAULT, copy)
    if check(copy):
        print("self-test: the clean copy fails", file=sys.stderr)
        return 1
    target = copy / "src" / "fraction.rs"
    original = target.read_bytes()
    cases = []
    target.write_bytes(original + b" ")
    cases.append(("changed", "src/fraction.rs", check(copy)))
    target.write_bytes(original)
    target.unlink()
    cases.append(("missing", "src/fraction.rs", check(copy)))
    target.write_bytes(original)
    (copy / "extra.txt").write_text("x", encoding="utf-8")
    cases.append(("extra", "extra.txt", check(copy)))
    (copy / "extra.txt").unlink()
    (copy / "link.rs").symlink_to(target)
    cases.append(("linked", "link.rs", check(copy)))
    (copy / "link.rs").unlink()
    bad = [name for name, rel, errs in cases if not any(e.startswith(rel + ":") for e in errs)]
    shutil.rmtree(work)
    if bad:
        print(f"self-test: not found: {', '.join(bad)}", file=sys.stderr)
        return 1
    print("check_core_snapshot: self-test OK")
    return 0


def main(argv: list[str]) -> int:
    """Run the check or the self-test and return the exit code."""
    if argv == ["--self-test"]:
        return self_test()
    folder = Path(argv[0]) if argv else DEFAULT
    errors = check(folder)
    for error in errors:
        print(f"check_core_snapshot: {error}", file=sys.stderr)
    if errors:
        return 1
    print(f"check_core_snapshot: {len(listed(folder))} files match {folder}/SNAPSHOT")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
