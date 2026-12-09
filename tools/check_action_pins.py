"""Gate check: workflow action pins. Offline; never calls the network.

Fails when a workflow pins pypa/gh-action-pypi-publish to the known-bad commit,
or when a `uses: owner/repo@<ref>` line has a ref that is not 40 lowercase hex characters.
Usage: check_action_pins.py [--self-test] [workflow files...]
"""

import re
import sys
import tempfile
from pathlib import Path

BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
BAD_PIN_RE = re.compile(r"pypa/gh-action-pypi-publish@" + BAD_PYPI_PIN)
USES_RE = re.compile(r"^\s*(?:-\s+)?uses:\s+([A-Za-z0-9._-]+/[A-Za-z0-9._/-]+)@(\S+)")
SHA_RE = re.compile(r"^[0-9a-f]{40}$")
GOOD_PYPI_PIN = "7245906fb61fa33a13554f9d5fb856fe61758086"
GOOD_CHECKOUT_PIN = "11bd71901bbe5b1630ceea73d27597364c9af683"


def check_text(name: str, text: str) -> list[str]:
    """Return one problem message per bad line, each naming the file and line number."""
    problems = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PIN_RE.search(line):
            problems.append(f"{name}:{number}: pins pypa/gh-action-pypi-publish to a missing sha")
            continue
        match = USES_RE.match(line)
        if match and not SHA_RE.match(match.group(2)):
            problems.append(f"{name}:{number}: uses ref is not a 40-character lowercase hex commit")
    return problems


def self_test() -> None:
    """Check the bad pin, a short sha and a correct file against check_text."""
    good = (
        f"      - uses: pypa/gh-action-pypi-publish@{GOOD_PYPI_PIN} # v1.14.3\n"
        f"      - uses: actions/checkout@{GOOD_CHECKOUT_PIN} # v4.2.2\n"
    )
    bad_pin = f"      - uses: pypa/gh-action-pypi-publish@{BAD_PYPI_PIN} # v1.14.3\n"
    short_sha = "      - uses: actions/checkout@11bd719 # v4.2.2\n"
    cases = [
        ("bad pin", bad_pin, True),
        ("short sha", short_sha, True),
        ("correct file", good, False),
    ]
    with tempfile.TemporaryDirectory() as tmp:
        for label, text, should_fail in cases:
            path = Path(tmp) / "wf.yml"
            path.write_text(text, encoding="utf-8")
            problems = check_text(str(path), path.read_text(encoding="utf-8"))
            if bool(problems) != should_fail:
                message = f"self-test failed: {label}: {problems}"
                raise SystemExit(message)
            if should_fail and not problems[0].startswith(f"{path}:1:"):
                message = f"self-test failed: {label} does not name line 1"
                raise SystemExit(message)
    print("check_action_pins self-test: bad pin, short sha and correct file behave as expected")


def main(argv: list[str]) -> int:
    """Run the self-test, or check the given workflow files (default: all of .github/workflows)."""
    if argv == ["--self-test"]:
        self_test()
        return 0
    files = argv or sorted(str(p) for p in Path(".github/workflows").glob("*.yml"))
    problems: list[str] = []
    for name in files:
        problems.extend(check_text(name, Path(name).read_text(encoding="utf-8")))
    if problems:
        print("\n".join(problems), file=sys.stderr)
        return 1
    print(f"action pins: {len(files)} workflow files checked")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
