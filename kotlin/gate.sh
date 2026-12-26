#!/usr/bin/env bash
# Kotlin package gate: wrappers up to date, tests, and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "Kotlin: javac is not installed" >&2; exit 1; }
command -v java >/dev/null 2>&1 || { echo "Kotlin: java is not installed" >&2; exit 1; }
stdlib="$(dirname "$(readlink -f "$(command -v kotlinc)")")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "Kotlin: kotlin-stdlib.jar is not in $stdlib" >&2; exit 1; }

python3 tools/gen_kotlin.py --check
cargo build --release --offline --locked -p ricemath-orbit-capi
lib="$PWD/target/release/libricemath_orbit_capi.so"
test -s "$lib"

out=target/kotlin
rm -rf "$out"
mkdir -p "$out/java" "$out/classes" "$out/example"
javac --release 22 -d "$out/java" $(find java/src/main -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" \
  $(find kotlin/src/main kotlin/src/test -name '*.kt' | sort)

run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.orbit.lib="$lib" \
    -cp "$out/classes:$out/java:$stdlib" "$@"
}
for name in coverage replay errors page; do
  run TestMainKt "$name"
done

# The example and its output come from the page.
awk '/^```kotlin$/ {on=1; next} /^```$/ {if (on) exit} on' kotlin/README.md > "$out/example/Example.kt"
awk '/^Its output:$/ {seen=1} seen && /^```text$/ {on=1; next} /^```$/ {if (on) exit} on' \
  kotlin/README.md > "$out/example/expected.txt"
test -s "$out/example/Example.kt"
test -s "$out/example/expected.txt"
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/example/classes" \
  "$out/example/Example.kt"
java --enable-native-access=ALL-UNNAMED -Dricemath.orbit.lib="$lib" \
  -cp "$out/example/classes:$out/classes:$out/java:$stdlib" ExampleKt > "$out/example/actual.txt"
diff "$out/example/expected.txt" "$out/example/actual.txt"
echo "Kotlin package tests OK"
