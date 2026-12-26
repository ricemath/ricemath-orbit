#!/usr/bin/env bash
# Swift package gate: generated files, build, XCTest tests, and the example of the page.
set -euo pipefail
here=${BASH_SOURCE[0]%/*}
if [ "$here" = "${BASH_SOURCE[0]}" ]; then here=.; fi
cd "$here/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

root=$PWD
scratch=$root/target/swift
mkdir -p "$scratch"

python3 -I tools/gen_swift.py --check

cargo build --release --offline --locked -p ricemath-orbit-capi
test -s target/release/libricemath_orbit_capi.so

# The replay tests read tests/fixtures and tests/data of the repository (the files of the Java replay).
flags=(--package-path swift --scratch-path "$scratch" -Xswiftc -warnings-as-errors
  -Xlinker -L -Xlinker "$root/target/release" -Xlinker -rpath -Xlinker "$root/target/release")

swift test "${flags[@]}" 2>&1 | tee "$scratch/test.log"
if grep -q 'warning:' "$scratch/test.log"; then echo "Swift: a warning is an error" >&2; exit 1; fi
if grep -q 'skipped' "$scratch/test.log"; then echo "Swift: a test was skipped" >&2; exit 1; fi
count=$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\{0,1\}, with 0 failures (0 unexpected).*/\1/p' \
  "$scratch/test.log" | tail -n 1)
if [ -z "$count" ] || [ "$count" -lt 1 ]; then echo "Swift: no test was executed" >&2; exit 1; fi
if grep -q 'with [1-9][0-9]* failure' "$scratch/test.log"; then echo "Swift: a test failed" >&2; exit 1; fi
echo "Swift: $count XCTest tests executed"

swift run "${flags[@]}" RiceMathOrbitExample > "$scratch/example.out"
python3 -I - "$scratch/example.out" <<'PYCODE'
import pathlib
import re
import sys

page = pathlib.Path("swift/README.md").read_text()
section = page.split("\n## Example\n", 1)[1].split("\n## ", 1)[0]
program = re.search(r"```swift\n(.*?)```", section, re.S)
output = re.search(r"```text\n(.*?)```", section, re.S)
if program is None or output is None:
    sys.exit("Swift: the page has no example or no output block")
source = pathlib.Path("swift/Sources/RiceMathOrbitExample/main.swift").read_text()
if program.group(1).strip() != source.strip():
    sys.exit("Swift: the example of the page is not main.swift")
ran = pathlib.Path(sys.argv[1]).read_text()
if output.group(1).strip() != ran.strip():
    sys.exit("Swift: the output of the example differs from the page")
print("Swift: the example of the page ran and its output matches")
PYCODE
echo "Swift gate OK"
