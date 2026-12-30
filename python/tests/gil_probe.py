"""Print the lock state of the interpreter before and after the import of the package.

Run in a fresh process: `python gil_probe.py`. It prints two words, `True` or `False`.
"""

import importlib
import sys


def state() -> bool:
    """Return True when the interpreter lock is on (a build with no switch always has it)."""
    probe = getattr(sys, "_is_gil_enabled", None)
    return True if probe is None else bool(probe())


def main() -> None:
    """Read the state, import the package, read the state again."""
    before = state()
    importlib.import_module("pyrmathorbit")

    print(before, state())


if __name__ == "__main__":
    main()
