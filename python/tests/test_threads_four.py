"""Four threads give the same bits as one thread; the module keeps the interpreter lock off."""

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
    probe = subprocess.run(
        [sys.executable, "-X", "gil=0", "-c", "import sys; print(sys._is_gil_enabled())"],
        capture_output=True,
        text=True,
        check=False,
    )
    if probe.returncode != 0 or probe.stdout.strip() != "False":
        return
    code = (
        "import sys\n"
        "assert not sys._is_gil_enabled()\n"
        "import pyrmathorbit\n"
        "assert not sys._is_gil_enabled()\n"
    )
    done = subprocess.run(
        [sys.executable, "-X", "gil=0", "-c", code], capture_output=True, text=True, check=False
    )
    assert done.returncode == 0, done.stderr
