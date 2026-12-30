# Copyright (c) 2026 Kevin J. Rice
"""The import of the package keeps the GIL state; a free-threaded Python has no GIL."""

import asyncio
import json
import os
import sys
import sysconfig
from pathlib import Path

import gil_probe
import pyrmathunitsglue as glue

FOLDER = str(Path(glue.__file__).resolve().parent.parent)
PROBE = Path(__file__).with_name("gil_probe.py")


async def _run_probe() -> tuple[int | None, str, str]:
    """Run the probe in a fresh process that finds the package as this test does."""
    env = {**os.environ, "PYTHONPATH": FOLDER}
    process = await asyncio.create_subprocess_exec(
        sys.executable,
        str(PROBE),
        env=env,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=50)
    return process.returncode, stdout.decode(), stderr.decode()


def test_import_keeps_gil_state() -> None:
    """Given a fresh process, when it imports the package, then the GIL state is unchanged."""
    code, out, err = asyncio.run(_run_probe())
    assert code == 0, err
    before, after = json.loads(out)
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
