"""The compiled module declares `gil_used = false`: the import does not turn the lock on."""

import subprocess
import sys
import sysconfig
from pathlib import Path

PROBE = Path(__file__).with_name("gil_probe.py")


def compare(pair: list[str], *, free_threaded: bool) -> str:
    """Return an empty text when the pair is right, else the fault."""
    if len(pair) != len(("before", "after")) or pair[0] != pair[1]:
        return f"the lock state changed on import: {pair}"
    if free_threaded and pair != ["False", "False"]:
        return f"a free-threaded Python shows a lock: {pair}"
    return ""


def test_probe_in_a_fresh_process() -> None:
    """Given a fresh process, when the package loads, then the lock state stays the same."""
    done = subprocess.run(
        [sys.executable, "-B", "-"],
        input=PROBE.read_text(encoding="utf-8"),
        capture_output=True,
        encoding="utf-8",
        check=True,
        timeout=60,
    )
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert compare(done.stdout.split(), free_threaded=free) == "", done.stdout


def test_compare_finds_a_wrong_pair() -> None:
    """Given a wrong pair, when compared, then a fault is returned."""
    assert compare(["False", "True"], free_threaded=False)
    assert compare(["True", "True"], free_threaded=True)
    assert compare(["True"], free_threaded=False)
    assert not compare(["True", "True"], free_threaded=False)
    assert not compare(["False", "False"], free_threaded=True)
