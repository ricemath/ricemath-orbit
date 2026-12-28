#!/usr/bin/env bash
# Pack the C# package for this platform into target/csharp/pkg, then run the replay against that folder only.
# The C library must be built first (target/release). No other package source and no library variable.
# NATIVE_STAGE (optional): a folder with runtimes/<rid>/native/ files for several platforms (used by nuget.yml).
set -euo pipefail
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_CLI_HOME="${DOTNET_CLI_HOME:-$PWD/target/csharp/home}"
mkdir -p "$DOTNET_CLI_HOME" target/csharp
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) rid=linux-x64; file=libricemath_orbit_capi.so ;;
  Linux-aarch64|Linux-arm64) rid=linux-arm64; file=libricemath_orbit_capi.so ;;
  Darwin-x86_64) rid=osx-x64; file=libricemath_orbit_capi.dylib ;;
  Darwin-arm64) rid=osx-arm64; file=libricemath_orbit_capi.dylib ;;
  MINGW*-x86_64|MSYS*-x86_64|CYGWIN*-x86_64) rid=win-x64; file=ricemath_orbit_capi.dll ;;
  MINGW*|MSYS*|CYGWIN*) rid=win-arm64; file=ricemath_orbit_capi.dll ;;
  *) echo "unknown platform" >&2; exit 1 ;;
esac
stage=${NATIVE_STAGE:-$PWD/target/csharp/stage}
if [[ -z "${NATIVE_STAGE:-}" ]]; then
  test -s "target/release/$file"
  rm -rf "$stage"
  mkdir -p "$stage/runtimes/$rid/native"
  cp "target/release/$file" "$stage/runtimes/$rid/native/$file"
fi
rm -rf target/csharp/pkg target/csharp/replay-packages
mkdir -p target/csharp/pkg
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
dotnet pack csharp/src/RiceMath.Orbit.csproj --nologo -v quiet -c Release -p:NativeStage="$stage"
package=target/csharp/pkg/RiceMath.Orbit.$version.nupkg
test -s "$package"
unzip -p "$package" RiceMath.Orbit.nuspec > target/csharp/package.nuspec
for field in "<version>$version</version>" '<license type="expression">MIT OR Apache-2.0</license>' '<readme>README.md</readme>' '<repository type="git" url="https://github.com/ricemath/ricemath-orbit"'; do
  grep -qF "$field" target/csharp/package.nuspec || { echo "package metadata lacks: $field" >&2; exit 1; }
done
if grep -q '<dependency ' target/csharp/package.nuspec; then echo "package has a dependency" >&2; exit 1; fi
# The list goes to a file first: "grep -q" can close a pipe before unzip ends, and pipefail then fails the step.
unzip -l "$package" > target/csharp/package.list
grep -qF "runtimes/$rid/native/$file" target/csharp/package.list
grep -qF 'lib/net10.0/RiceMath.Orbit.xml' target/csharp/package.list
# Replay: the test program, built against the package from the local folder only.
unset RICEMATH_ORBIT_LIB
export NUGET_PACKAGES="$PWD/target/csharp/replay-packages"
dotnet build csharp/replay/Replay.csproj --nologo -v quiet -p:PackageVersion="$version" --source "$PWD/target/csharp/pkg"
dotnet target/csharp/bin/Replay/Debug/net10.0/RiceMath.Orbit.Replay.dll
