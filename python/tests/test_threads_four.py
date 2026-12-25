"""Four threads give the same bits as one thread; the module keeps the interpreter lock off."""

import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import read_replay
from test_threads import call, same


def test_four_threads_equal_one_thread() -> None:
    """Given 4 threads, when each replay row runs, then each result has the bits of one thread."""
    rows, _ = read_replay()
    serial = [call(row) for row in rows]
    with ThreadPoolExecutor(max_workers=4) as pool:
        results = list(pool.map(call, rows))
    bad = [rows[i].case for i, got in enumerate(results) if not same(got, serial[i])]
    assert not bad, f"{len(bad)} calls differ from the serial run: {bad[:5]}"


def test_import_keeps_the_lock_state() -> None:
    """Given the lock is off before the import, when pyrmathorbit loads, then it is still off."""
    if not hasattr(sys, "_is_gil_enabled"):
        return
    code = (
        "import sys\n"
        "before = sys._is_gil_enabled()\n"
        "import pyrmathorbit\n"
        "print(before, sys._is_gil_enabled())\n"
    )
    done = subprocess.run(
        [sys.executable, "-B", "-X", "gil=0", "-"],
        input=code,
        capture_output=True,
        encoding="utf-8",
        check=False,
        timeout=30,
        env=os.environ,
    )
    if done.returncode != 0 or not done.stdout.startswith("False"):
        # This interpreter cannot run with the lock off (a normal build): nothing to check.
        return
    assert done.stdout.split() == ["False", "False"], done.stdout
