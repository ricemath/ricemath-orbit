#!/usr/bin/env bash
# Offline build, format check and test run for the C# binding, from the repository root.
# The C library must be built first (target/release). No package source is used.
set -euo pipefail
command -v dotnet >/dev/null 2>&1 || { echo "dotnet is not installed: the C# step cannot run" >&2; exit 1; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_CLI_HOME="${DOTNET_CLI_HOME:-$PWD/target/csharp/home}"
mkdir -p "$DOTNET_CLI_HOME"
case "$(uname -s)" in
  Darwin) file=libricemath_orbit_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) file=ricemath_orbit_capi.dll ;;
  *) file=libricemath_orbit_capi.so ;;
esac
test -s "target/release/$file"
dotnet build csharp/tests/Tests.csproj --nologo -v quiet
dotnet format csharp/tests/Tests.csproj --verify-no-changes --no-restore
dotnet format csharp/src/RiceMath.Orbit.csproj --verify-no-changes --no-restore
export RICEMATH_ORBIT_LIB="$PWD/target/release/$file"
dotnet target/csharp/bin/Tests/Debug/net10.0/RiceMath.Orbit.Tests.dll
