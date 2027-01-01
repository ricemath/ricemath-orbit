#!/usr/bin/env bash
set -euo pipefail

root=$PWD
bin="$root/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done
red=0
for pair in "kotlin kotlinc" "php php" "swift swift" "vb dotnet"; do
  set -- $pair
  script=$1
  tool=$2
  set +e
  output="$(PATH="$bin" "$bin/bash" "$root/$script/gate.sh" 2>&1)"
  status=$?
  set -e
  if [ "$status" -ne 1 ] || ! printf '%s\n' "$output" | grep -Fx "MISSING TOOL: $tool" >/dev/null 2>&1; then
    printf 'language gate check failed: %s status=%s output=%s\n' "$script" "$status" "$output" >&2
    red=1
  fi
  unset status
  if grep -Eq 'S[K]IPPED' "$root/$script/gate.sh"; then
    printf 'language gate check failed: skipped marker in %s\n' "$script" >&2
    red=1
  fi
done
if [ "$red" -ne 0 ]; then
  exit 1
fi
echo "Language gate missing-tool checks OK"
