#!/usr/bin/env bash
# Regenerate characterization pins; this is not an independent accuracy oracle.
set -euo pipefail
cd "$(dirname "$0")/../.."
artifacts=$(nice -n 10 cargo build --offline --locked -j 2 --lib --message-format=json)
link_text=$(python3 -c '
import json
import pathlib
import sys
items = [json.loads(line) for line in sys.stdin]
libs = [pathlib.Path(name) for item in items
        if item.get("reason") == "compiler-artifact"
        for name in item["filenames"] if name.endswith(".rlib")]
for directory in sorted({str(path.parent) for path in libs}):
    print("-L")
    print("dependency=" + directory)
print("--extern")
print("ricemath_orbit=" + str(next(p for p in libs if p.name.startswith("libricemath_orbit"))))
' <<< "$artifacts")
mapfile -t link_args <<< "$link_text"
CARGO_MANIFEST_DIR="$PWD" nice -n 10 rustc --edition=2024 tests/plain_api_unchanged.rs \
  "${link_args[@]}" -o target/plain-api-snapshot
mkdir -p tests/data
target/plain-api-snapshot > tests/data/plain_api.txt.tmp
mv tests/data/plain_api.txt.tmp tests/data/plain_api.txt
