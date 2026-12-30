# Copyright (c) 2026 Kevin J. Rice
"""The import of the package keeps the GIL state; a free-threaded Python has no GIL."""

import json
import subprocess
import sys
import sysconfig
from pathlib import Path

import gil_probe
import pyrmathunitsglue as glue

PROBE = Path(__file__).with_name("gil_probe.py")


def test_import_keeps_gil_state() -> None:
    """Given a fresh process, when it imports the package, then the GIL state is unchanged."""
    package_folder = str(Path(glue.__file__).resolve().parent.parent)
    done = subprocess.run(
        [sys.executable, str(PROBE)],
        capture_output=True,
        text=True,
        check=False,
        env={"PYTHONPATH": package_folder},
        timeout=50,
    )
    assert done.returncode == 0, done.stderr
    before, after = json.loads(done.stdout)
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert before == after
    if free:
        assert before is False
        assert after is False
    assert gil_probe.same_state(before=before, after=after, free_threaded=free)


def test_compare_rejects_wrong_pairs() -> None:
    """Given a changed pair or a lock on a free-threaded build, then the compare says no."""
    assert not gil_probe.same_state(before=False, after=True, free_threaded=False)
    assert not gil_probe.same_state(before=True, after=True, free_threaded=True)
    assert gil_probe.same_state(before=True, after=True, free_threaded=False)
    assert gil_probe.same_state(before=False, after=False, free_threaded=True)
