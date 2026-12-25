#!/usr/bin/env bash
# Install the pyrmathorbit source package into a new virtual environment with no built C library,
# then run the replay test on it. Usage: sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail
dir=${1:?folder with the .tar.gz}
results=$(realpath "${2:?results file}")
root=$(cd "$(dirname "$0")/../.." && pwd)
mapfile -t archives < <(find "$dir" -maxdepth 1 -name 'pyrmathorbit-*.tar.gz' | sort)
[[ ${#archives[@]} -eq 1 ]] || { echo "need exactly one pyrmathorbit-*.tar.gz in $dir" >&2; exit 1; }
archive=$(realpath "${archives[0]}")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
unset RICEMATH_ORBIT_LIB PYTHONPATH
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[[ -x $py ]] || py="$work/venv/Scripts/python.exe"
if "$py" -c 'import maturin' >/dev/null 2>&1; then
  "$py" -m pip install --quiet --no-deps --no-build-isolation "$archive"
else
  # maturin is only a program: build the wheel from the unpacked archive and install it.
  mkdir "$work/src" "$work/wheels"
  tar -xzf "$archive" -C "$work/src"
  (cd "$work/src"/pyrmathorbit-* && maturin build --release --offline --out "$work/wheels")
  "$py" -m pip install --quiet --no-deps --no-index --find-links "$work/wheels" pyrmathorbit
fi
cd "$work"
"$py" -I - <<'PYCODE'
import importlib.util
import pathlib

spec = importlib.util.find_spec("pyrmathorbit")
package = pathlib.Path(spec.origin).parent
if (package / "_lib").exists():
    raise SystemExit(f"the install has {package / '_lib'}")
from pyrmathorbit import _native

module = importlib.util.find_spec("pyrmathorbit._native_pyo3").origin
name = getattr(_native.LIB, "_name", None)
print("module file", module, "loaded by ctypes", name)
if pathlib.Path(name).resolve() != pathlib.Path(module).resolve():
    raise SystemExit(f"the ctypes layer loaded {name}, not {module}")
PYCODE
env PYTHONDONTWRITEBYTECODE=1 RICEMATH_ORBIT_RESULTS="$results" \
  "$py" -m pytest -q -p no:cacheprovider "$root/python/tests/test_replay.py"
