# Gate step of the repository basics, the parts list and the pkg-config file. Sourced by tools/gate.sh.
step "Repository basics: files, one version, workflows, links, words, package"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "C library: parts list and pkg-config file of the archive"
basics_tmp="$(mktemp -d)"
python3 -I tools/make_sbom.py ricemath-orbit-capi "$basics_tmp/capi.cdx.json"
test -s "$basics_tmp/capi.cdx.json"
mkdir -p "$basics_tmp/pkg/include" "$basics_tmp/pkg/lib"
cp capi/include/*.h "$basics_tmp/pkg/include/"
cp target/release/libricemath_orbit_capi.so "$basics_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_tmp/pkg" ricemath_orbit_capi
PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --exists ricemath_orbit_capi
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic $(PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --cflags ricemath_orbit_capi) \
  capi/examples/example.c $(PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --libs ricemath_orbit_capi) -lm \
  -o "$basics_tmp/example"
LD_LIBRARY_PATH="$basics_tmp/pkg/lib" "$basics_tmp/example" > "$basics_tmp/example.actual"
diff -u target/capi/example.expected "$basics_tmp/example.actual"
