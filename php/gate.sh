#!/usr/bin/env bash
# PHP package: generated files are current, C library builds, tests and the page example run.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'if (PHP_VERSION_ID < 80200) { fwrite(STDERR, "PHP is older than 8.2: " . PHP_VERSION . "\n"); exit(1); }'
php -r 'if (!extension_loaded("ffi")) { fwrite(STDERR, "the PHP extension ffi is not loaded\n"); exit(1); }'
python3 -I tools/gen_php.py --check
cargo build --release --offline --locked -p ricemath-orbit-capi
lib="$PWD/target/release/libricemath_orbit_capi.so"
case "$(uname -s)" in
  Darwin) lib="$PWD/target/release/libricemath_orbit_capi.dylib" ;;
  MINGW*|MSYS*|CYGWIN*) lib="$PWD/target/release/ricemath_orbit_capi.dll" ;;
esac
test -s "$lib"
mkdir -p target/php
# The replay data is in tests/fixtures and tests/data, which the Java step reads too.
find php -name '*.php' -print0 | sort -z | xargs -0 -n1 php -l >/dev/null
for test in coverage replay errors loader page; do
  RICEMATH_ORBIT_LIB="$lib" php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$test.php"
done
echo "PHP package OK"
