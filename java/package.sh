#!/usr/bin/env bash
# Offline package and replay, from the repository root. Optional argument: native resource tree.
set -euo pipefail
out=target/java
resources=${1:-$out/resources}
replay=false
if [ "${1:-}" = --replay ]; then replay=true; fi
case "$(uname -s)" in
  Linux) os=linux; file=libricemath_orbit_capi.so ;;
  Darwin) os=macos; file=libricemath_orbit_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) os=windows; file=ricemath_orbit_capi.dll ;;
  *) echo 'unsupported Java package host OS' >&2; exit 1 ;;
esac
case "$(uname -m)" in
  x86_64|amd64) arch=x86_64 ;;
  aarch64|arm64) arch=aarch64 ;;
  *) echo 'unsupported Java package host architecture' >&2; exit 1 ;;
esac
platform=$os-$arch
mkdir -p "$out/main" "$out/test" "$out/doc"
if [ "$replay" = true ]; then
  dependency=$2
else
  mkdir -p "$resources/native/$platform" "$resources/META-INF"
  if [ "$#" -eq 0 ]; then
    cp "target/release/$file" "$resources/native/$platform/"
  fi
  test -s "$resources/native/$platform/$file"
  cp LICENSE-MIT LICENSE-APACHE NOTICE "$resources/META-INF/"
  javac --release 22 -Xlint:all -Werror -d "$out/main" $(find java/src/main -name '*.java' | sort)
  dependency=$out/ricemath-orbit.jar
  jar --create --file "$dependency" -C "$out/main" . -C "$resources" .
fi
javac --release 22 -Xlint:all -Werror -cp "$dependency" -d "$out/test" $(find java/src/test -name '*.java' | sort)
# The dependency jar is the only source of the public API and the native library.
# Git Bash needs a semicolon-separated, Windows-compatible Java class path.
if [ "$os" = windows ]; then
  classpath="$(cygpath -m "$dependency");$(cygpath -m "$out/test")"
else
  classpath="$dependency:$out/test"
fi
unset RICEMATH_ORBIT_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH JAVA_TOOL_OPTIONS JDK_JAVA_OPTIONS _JAVA_OPTIONS
for test in ReplayTest RelativeTest CoverageTest ErrorTest MeasuredTest UncertainTest CompatTest ThreadTest ReadmeTest; do
  private_tmp=$(mktemp -d)
  if [ "$os" = windows ]; then private_tmp=$(cygpath -m "$private_tmp"); fi
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= -Djava.io.tmpdir="$private_tmp" \
    -cp "$classpath" "$test"
  # The loader must unload and remove both its extracted file and private directory.
  test -z "$(find "$private_tmp" -mindepth 1 -print -quit)"
  rmdir "$private_tmp"
done
for names in 'MissingOS MissingArch missingos-missingarch' 'Mac_OS_X MissingArch macos-missingarch' \
  'Windows_11 MissingArch windows-missingarch' 'Darwin MissingArch macos-missingarch' \
  'Linux MissingArch linux-missingarch'; do
  java --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp "$classpath" LoaderTest $names
done
javadoc --release 22 -Xdoclint:all -Werror -quiet -d "$out/doc" -sourcepath java/src/main/java com.ricemath.orbit
java -cp "$classpath" PackageTest
printf 'Java jar replay and packaging OK\n'
