#!/usr/bin/env bash
# Visual Basic: build, tests and the example of the page, over the C# assembly. Run from any folder.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_CLI_HOME="$PWD/target/vb/home"
mkdir -p "$DOTNET_CLI_HOME" target/vb/nosrc
cargo build --release --offline --locked -p ricemath-orbit-capi
case "$(uname -s)" in
  Darwin) file=libricemath_orbit_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) file=ricemath_orbit_capi.dll ;;
  *) file=libricemath_orbit_capi.so ;;
esac
test -s "target/release/$file"
export RICEMATH_ORBIT_LIB="$PWD/target/release/$file"
# The replay data is in tests/fixtures and tests/data, in the repository.
for proj in vb/tests/RiceMath.Orbit.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$proj" -p:RestoreSources="$PWD/target/vb/nosrc" --nologo -v quiet
  dotnet build "$proj" -c Release -warnaserror --no-restore --nologo -v quiet
done
dotnet target/vb/bin/RiceMath.Orbit.Vb.Tests/Release/net10.0/RiceMath.Orbit.Vb.Tests.dll
dotnet target/vb/bin/RiceMath.Orbit.Vb.Example/Release/net10.0/RiceMath.Orbit.Vb.Example.dll > target/vb/example.out
# The example and its output come from the page.
python3 -I - target/vb/example.out <<'PY'
import re, sys
page = open("vb/README.md", encoding="utf-8").read()
code = re.search(r"```vb\n(.*?)```\n\s*Output:\s*```text\n(.*?)```", page, re.S)
assert code, "vb/README.md has no vb example with its output"
src = open("vb/example/Program.vb", encoding="utf-8").read()
assert code.group(1).strip() == src.strip(), "the example of the page differs from vb/example/Program.vb"
got = open(sys.argv[1], encoding="utf-8").read()
assert code.group(2).strip() == got.strip(), "the output of the page differs:\n" + got
print("Visual Basic: example output matches the page")
PY
echo "Visual Basic: OK"
