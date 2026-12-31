#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
# An earlier R on PATH can be installed and still be unable to load testthat.
# The prefix ~/.local/rlang ships R and testthat together. Put only those two
# binaries in front of PATH: the rest of that prefix includes gcc, cc, curl
# and sed, which must not hide the tools later steps call.
rlang_root="${HOME}/.local/rlang"
if [ -x "${rlang_root}/bin/R" ] && [ -x "${rlang_root}/bin/Rscript" ]; then
  if ! Rscript -e 'library(testthat)' >/dev/null 2>&1; then
    r_front=$(mktemp -d "${TMPDIR:-/tmp}/ricemath-orbit-r.XXXXXX")
    ln -s "${rlang_root}/bin/R" "${r_front}/R"
    ln -s "${rlang_root}/bin/Rscript" "${r_front}/Rscript"
    PATH="${r_front}:${PATH}"
    export PATH
  fi
fi
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"
}
# Empty when the active toolchain has the Windows target; otherwise +TOOLCHAIN.
XLL_CARGO_PLUS=""
require_target() {
  local installed line name
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) return 0 ;;
  esac
  # A toolchain file can select a compiler whose target list omits a target that
  # is installed on another toolchain. The Windows library build uses that one.
  if [ "$1" = "x86_64-pc-windows-gnu" ]; then
    while IFS= read -r line; do
      name=${line%% *}
      [ -n "$name" ] || continue
      installed=$(rustup "+$name" target list --installed 2>/dev/null) || continue
      case $'\n'"$installed"$'\n' in
        *$'\n'"$1"$'\n'*) XLL_CARGO_PLUS="+$name"; return 0 ;;
      esac
    done < <(rustup toolchain list 2>/dev/null)
  fi
  fail "required Rust target $1 is not installed (rustup target add $1)"
}

for tool in c++ cargo cc clang-tidy cppcheck dotnet g++ gcc go gofumpt goimports \
  golangci-lint java javac javadoc mh_lint mh_metric mh_style mkoctfile node octave perl \
  perlcritic perltidy prove pyright python3 ruff rustup staticcheck tsc wine \
  x86_64-w64-mingw32-gcc eslint prettier R Rscript; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
for package in @types/node typescript-eslint; do
  [ -d "$JS_TOOLS/node_modules/$package" ] || fail "required JavaScript package $package is not installed"
done
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "shared number crate: the checked copy in vendor/generated/num-core matches its SNAPSHOT"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "bibliography register: tests of the check, then the check of the real register (standard library only)"
python3 -I tests/bibliography/run_tests.py
python3 -I tools/bibliography.py --check

step "action pins: no known-bad publish pin, every uses: line has a full commit hash (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows

step "workflow actions are pinned by full commit hash"
(
  shopt -s nullglob
  uses='^[[:space:]]*(-[[:space:]]*)?uses:'
  pinned='^[[:space:]]*(-[[:space:]]*)?uses: [[:alnum:]_.-]+/[[:alnum:]_.-]+(/[[:alnum:]_./-]+)?@[[:xdigit:]]{40} # [^[:space:]]+([[:space:]].*)?$'
  for workflow in .github/workflows/*.yml; do
    while IFS= read -r line || [ -n "$line" ]; do
      if [[ "$line" =~ $uses && ! "$line" =~ $pinned ]]; then
        fail "$workflow: action must use a full commit hash and # TAG: $line"
      fi
    done < "$workflow"
  done
)

step "workflow files name no retired macOS runner"
python3 -I tools/check_runners.py --self-test
python3 -I tools/check_runners.py

step "npm.yml: manual run is a dry run, publish only from tag npm-v* in environment npm"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "user pages: shared plain words and page contract"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
step "user text: no plan row, no task name in user text (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "NOTICE: holds the licence texts of the crates that compiled packages contain (third_party_notices.py --check)"
python3 -I tools/third_party_notices.py --check

step "wheels.yml: py-v tag publish job and trusted publishing"
python3 -I - <<'PYCODE'
import pathlib
import re


def check(condition, message):
    if not condition:
        raise SystemExit(f"wheels.yml: {message}")


text = pathlib.Path(".github/workflows/wheels.yml").read_text()
lines = text.splitlines()
check(re.search(r'^  push:\n    tags: \["py-v\*"\]$', text, re.MULTILINE) is not None,
      "push trigger must be tags py-v*")
check(not re.search(r'tags:.*"v\*"', text), "no v* tag trigger may remain")
check(re.search(r'^  workflow_dispatch:$', text, re.MULTILINE) is not None,
      "workflow_dispatch trigger required")
jobs = re.split(r'^  (?=[A-Za-z_-]+:$)', text.split("\njobs:\n", 1)[1], flags=re.MULTILINE)
blocks = {}
for job in jobs:
    if not job.strip():
        continue
    name = job.split(":", 1)[0]
    blocks[name] = job
check("publish" in blocks, "job publish is missing")
check("wheels" in blocks, "build job wheels is missing")
publish = blocks["publish"]
check(re.search(r'^    needs: wheels$', publish, re.MULTILINE) is not None,
      "publish must need the build job wheels")
check(re.search(r"^    if: startsWith\(github\.ref, 'refs/tags/py-v'\)$", publish, re.MULTILINE),
      "publish must run only on refs/tags/py-v")
check(re.search(r'^      name: pypi$', publish, re.MULTILINE) is not None,
      "publish environment must be pypi")
check(re.search(r'^      url: https://pypi\.org/p/pyrmathorbit$', publish, re.MULTILINE) is not None,
      "publish environment url must be https://pypi.org/p/pyrmathorbit")
check("pypa/gh-action-pypi-publish@" in publish, "publish step must use pypa/gh-action-pypi-publish")
check("pyproject.toml" in publish and "GITHUB_REF_NAME" in publish,
      "publish must check the version against the tag")
check("pattern: wheels-*" in publish, "publish must download wheels-* artifacts")
for name, block in blocks.items():
    if name == "publish":
        continue
    check("id-token" not in block, f"job {name} must not set id-token")
check(publish.count("id-token: write") == 1, "publish must set id-token: write")
PYCODE

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PYCODE'
import json
import pathlib
import re


def check(condition, message):
    if not condition:
        raise SystemExit(f"release files: {message}")


def scalar(value):
    # The release template uses plain or double-quoted single-line scalars.
    value = value.strip()
    return json.loads(value) if value.startswith('"') else value


try:
    citation = pathlib.Path("CITATION.cff").read_text()
    zenodo = json.loads(pathlib.Path(".zenodo.json").read_text())
    fields = {}
    for key in ("cff-version", "title", "license"):
        values = re.findall(rf"^{key}:\s*([^\n]+)$", citation, re.MULTILINE)
        check(len(values) == 1, f"CITATION.cff needs one {key}")
        fields[key] = scalar(values[0])
    check(fields["cff-version"] == "1.2.0", "cff-version must be 1.2.0")
    check(bool(fields["title"]), "CITATION.cff title must not be empty")
    check(fields["license"] == "MIT OR Apache-2.0", "CITATION.cff license")
    for match in re.finditer(
        r'^\s*(?:-\s*)?(orcid|doi|date-released):([^\n]*)$', citation, re.MULTILINE
    ):
        check(match[2].strip() == '""', f"CITATION.cff {match[1]} must be absent or empty")
    check(zenodo["title"] == fields["title"], "titles must match")
    check(zenodo["license"] == "MIT OR Apache-2.0", ".zenodo.json license")
    for key in ("doi", "publication_date"):
        check(zenodo[key] == "", f".zenodo.json {key} must be empty")
    check(isinstance(zenodo["creators"], list) and bool(zenodo["creators"]), "creators required")
    for creator in zenodo["creators"]:
        check(creator["orcid"] == "", "creator orcid must be empty")
except (OSError, ValueError, KeyError, TypeError) as error:
    raise SystemExit(f"release files: {error}") from error
PYCODE

step "crates.io package: file list and size"
python3 -I - <<'PYCODE'
import os
import pathlib
import subprocess
import tarfile
import tempfile

# Paths that a test reads outside src/, tests/ and examples/ (the include list of Cargo.toml).
# A path that ends in "/" is a folder: each file under it is allowed.
EXTRA = (
    "capi/include/ricemath_orbit.h",
    "docs/uncertainty-scope.md",
    "benches/plain_calls.rs",
    "docs/guide/",
    "docs/sverif/report.md",
    "docs/sverif/followups.md",
    "spec/",
    "python/tests/test_replay.py",
    "capi/tests/replay.rs",
    "tools/lint/check_fn_docs.py",
)
ALLOWED = {
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
    *(path for path in EXTRA if not path.endswith("/")),
}
FOLDERS = ("src/", "tests/", "examples/", *(path for path in EXTRA if path.endswith("/")))
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000


def fail(message):
    raise SystemExit(f"crates.io package: {message}")


try:
    listing = subprocess.run(
        ["cargo", "package", "--list", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
except OSError as error:
    fail(f"cannot run cargo: {error}")
if listing.returncode != 0:
    fail(f"cargo package --list failed ({listing.returncode}): {listing.stderr.strip()}")
paths = [line.strip() for line in listing.stdout.splitlines() if line.strip()]
for path in paths:
    if path not in ALLOWED and not path.startswith(FOLDERS):
        fail(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"required file missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if pathlib.Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.unlink(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PYCODE

step "crates.io package: unpack it outside the repository and run its tests with no python3, node or git"
python3 -I - <<'PYCODE'
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

repo = pathlib.Path.cwd().resolve()
target_dir = repo / "target" / "package-test"
work = pathlib.Path(tempfile.mkdtemp(prefix="orbit-package-test-"))
try:
    # Until ricemath-core 0.1.3 is published, the packaged manifest has no [patch] table: give the
    # checked copy in vendor/ on the command line (see AGENTS.md section 1, point 4).
    patch = []
    vendored = repo / "vendor" / "generated" / "num-core"
    if vendored.is_dir():
        patch = ["--config", f"patch.crates-io.ricemath-core.path='{vendored}'"]
    packed = subprocess.run(
        ["cargo", "package", "--no-verify", "--allow-dirty", "--offline", *patch],
        capture_output=True, text=True, check=False,
    )
    if packed.returncode != 0:
        raise SystemExit(f"package test: cargo package failed: {packed.stderr.strip()}")
    crates = sorted((repo / "target" / "package").glob("ricemath-orbit-*.crate"))
    if len(crates) != 1:
        raise SystemExit(f"package test: expected one .crate file, found {len(crates)}")
    unpacked = work / "unpacked"
    unpacked.mkdir()
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(unpacked, filter="data")
    folders = [path for path in unpacked.iterdir() if path.is_dir()]
    if len(folders) != 1:
        raise SystemExit("package test: the crate file must hold one folder")
    # PATH with the build tools only; python3, node and git print a message and end with 127.
    bin_dir = work / "bin"
    bin_dir.mkdir()
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found is None:
            raise SystemExit(f"package test: {tool} not found")
        os.symlink(found, bin_dir / tool)
    for tool in ("python3", "node", "git"):
        script = bin_dir / tool
        script.write_text(f"#!/bin/sh\necho '{tool} is not available in the package test' >&2\nexit 127\n")
        script.chmod(0o755)
    env = dict(os.environ, PATH=str(bin_dir), CARGO_TARGET_DIR=str(target_dir))
    env.setdefault("HOME", str(pathlib.Path.home()))
    # The test files hold the path of the folder in which they were built: drop the old ones.
    subprocess.run(
        ["cargo", "clean", "--offline", "-p", "ricemath-orbit", *patch], cwd=folders[0], env=env,
        capture_output=True, text=True, check=False,
    )
    result = subprocess.run(
        ["cargo", "test", "--offline", "--no-fail-fast", *patch], cwd=folders[0], env=env,
        capture_output=True, text=True, check=False,
    )
    if result.returncode != 0:
        sys.stdout.write(result.stdout)
        sys.stderr.write(result.stderr)
        raise SystemExit("package test: cargo test failed in the unpacked package")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", result.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        raise SystemExit("package test: no test ran")
finally:
    shutil.rmtree(work, ignore_errors=True)
PYCODE

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "public functions keep their rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then
  echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'; b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi

step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

export RICEMATH_REPO_TESTS=1

rust_version=$(sed -n 's/^rust-version = "\([^"]*\)"$/\1/p' Cargo.toml)
[ -n "$rust_version" ] || fail "Cargo.toml rust-version is missing"
msrv_toolchain="${rust_version}.0"
if rustup run "$msrv_toolchain" rustc --version >/dev/null 2>&1; then
  step "minimum Rust version: cargo check with Rust $rust_version"
  RUSTUP_TOOLCHAIN="$msrv_toolchain" CARGO_TARGET_DIR=target/msrv \
    cargo check --offline --locked --release --workspace --lib $J
else
  if [ "${CI:-}" = true ]; then
    fail "minimum Rust toolchain $msrv_toolchain is not installed"
  fi
  printf 'minimum Rust version check not run: toolchain %s is not installed\n' "$msrv_toolchain"
fi
step "cargo test"
cargo test --offline --locked $J --workspace

step "Ada uncertainty coverage (each C _u/_propagate function has an Ada overload)"
cargo test --offline --locked $J --test ada_uncertainty_coverage

step "validation report matches committed output"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: each in-scope function of the scope page has _u and _propagate forms in the header"
python3 -I tools/check_scope_header.py --self-test
python3 -I tools/check_scope_header.py

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-orbit-capi
mkdir -p target/capi
test -s target/release/libricemath_orbit_capi.a

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-orbit-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_orbit_capi.a

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_orbit_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_orbit_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_orbit_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath

step "Go: build, vet, standard library only (go/)"
# Home cache directories can exist and still refuse new files. The Go tools
# write their caches inside this tree, which the gate can always create.
mkdir -p target/go-build-cache target/staticcheck-cache target/golangci-lint-cache
export GOCACHE="$PWD/target/go-build-cache"
export STATICCHECK_CACHE="$PWD/target/staticcheck-cache"
export GOLANGCI_LINT_CACHE="$PWD/target/golangci-lint-cache"
test ! -e go/go.sum
( ! grep -q '^require' go/go.mod )
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for copy in go/testdata/fixtures/*; do
  original="tests/fixtures/$(basename "$copy")"
  cmp -s "$copy" "$original" || fail "fixture copy differs: $copy and $original"
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
# Other gate runs on this machine can hold the golangci-lint lock: wait for it, do not fail.
(cd go && golangci-lint run --build-tags ricemath_capi --allow-serial-runners ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
go_alone=$(mktemp -d)
git archive --format=tar --output="$go_alone/go.tar" HEAD go
tar -xf "$go_alone/go.tar" -C "$go_alone"
(
  cd "$go_alone/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/orbit
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
) || { rm -rf "$go_alone"; fail "the module alone: a command failed in the copy of go/"; }
rm -rf "$go_alone"

step "Java: javac -Xlint:all -Werror, plain-Java tests, javadoc -Xdoclint:all (java/)"
require_tool jar
bash java/package.sh
node --test java/tests/workflow.mjs

step "C#: dotnet build without a package source, dotnet format --verify-no-changes, console tests (csharp/)"
require_tool dotnet
bash csharp/test.sh

step "C#: dotnet pack into target/csharp/pkg and replay against the package"
bash csharp/pack.sh

step "nuget.yml: builds and tests only: no publish step, no key, uploads nuget-package from ubuntu-24.04"
python3 -I - <<'PYCODE'
import pathlib
import re

text = pathlib.Path(".github/workflows/nuget.yml").read_text()
uses = re.findall(r"^\s*-?\s*uses:\s*(\S+)", text, re.M)
assert uses, "no uses line"
for ref in uses:
    assert re.fullmatch(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}", ref), ref
    assert not ref.startswith("ricemath/"), ref
assert "tags: ['v*']" in text and "branches: ['nuget/**']" in text and "workflow_dispatch:" in text
assert "NUGET_API_KEY" not in text and "nuget push" not in text and "environment:" not in text
assert "publish:" not in text
assert "name: nuget-package" in text and "target/csharp/pkg/*.nupkg" in text
assert "bash csharp/pack.sh" in text
PYCODE

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release -p ricemath-orbit-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_orbit_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-orbit-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs target/wasm/fixture_results.tsv
node --test wasm/tests/readme.mjs
node --test wasm/tests/measured.mjs wasm/tests/measured_jumps.mjs
node wasm/tests/izzo.mjs target/wasm/ricemath_orbit_wasm.wasm
node wasm/tests/three_body.mjs target/wasm/ricemath_orbit_wasm.wasm
node wasm/tests/tle.mjs target/wasm/ricemath_orbit_wasm.wasm
node wasm/tests/sgp4.mjs target/wasm/ricemath_orbit_wasm.wasm

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_orbit_wasm.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python

step "Python: pyright --verifytypes reports 100 percent type completeness"
command -v pyright >/dev/null 2>&1 || fail "required tool pyright is not installed (verifytypes step)"
PYTHONPATH=python pyright --verifytypes pyrmathorbit --ignoreexternal

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-orbit-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ORBIT_LIB="$PWD/target/release/libricemath_orbit_capi.so" RICEMATH_ORBIT_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: first-steps notebook is current and its stored outputs agree with the package"
RICEMATH_ORBIT_LIB="$PWD/target/release/libricemath_orbit_capi.so" PYTHONDONTWRITEBYTECODE=1 python3 -I tools/gen_notebook.py --self-test
RICEMATH_ORBIT_LIB="$PWD/target/release/libricemath_orbit_capi.so" PYTHONDONTWRITEBYTECODE=1 python3 -I tools/gen_notebook.py --check
RICEMATH_ORBIT_LIB="$PWD/target/release/libricemath_orbit_capi.so" PYTHONDONTWRITEBYTECODE=1 python3 -I tools/check_notebook.py --self-test
RICEMATH_ORBIT_LIB="$PWD/target/release/libricemath_orbit_capi.so" PYTHONDONTWRITEBYTECODE=1 python3 -I tools/check_notebook.py

step "Python: maturin wheel (pyo3 module + ctypes layer), install and replay through pyo3"
find target/wheels -maxdepth 1 -name 'pyrmathorbit-*.whl' -delete 2>/dev/null || true
command -v maturin >/dev/null || fail "required tool maturin is not installed (wheel step)"
mkdir -p python/pyrmathorbit/_lib
cp -f target/release/libricemath_orbit_capi.so capi/include/ricemath_orbit.h python/pyrmathorbit/_lib/
cp -f LICENSE-MIT LICENSE-APACHE NOTICE python/
(cd python && maturin build --release --locked --offline --compatibility linux --out ../target/wheels)
rm -f python/LICENSE-MIT python/LICENSE-APACHE python/NOTICE
mapfile -t WHEELS < <(find target/wheels -maxdepth 1 -name 'pyrmathorbit-0.1.2-cp311-abi3-*.whl' | sort)
[[ ${#WHEELS[@]} -eq 1 ]] || fail "expected one pyrmathorbit-0.1.2-cp311-abi3-<platform>.whl, found ${#WHEELS[@]}"
[[ $(find target/wheels -maxdepth 1 -name 'pyrmathorbit-*.whl' | wc -l) -eq 1 ]] || fail "more than one pyrmathorbit wheel"
python3 -I - "${WHEELS[0]}" <<'PYCODE'
import sys
import zipfile

names = set(zipfile.ZipFile(sys.argv[1]).namelist())
need = {
    "pyrmathorbit/__init__.py",
    "pyrmathorbit/_functions.py",
    "pyrmathorbit/_native.py",
    "pyrmathorbit/_errors.py",
    "pyrmathorbit/_lib/libricemath_orbit_capi.so",
    "pyrmathorbit/_lib/ricemath_orbit.h",
}
if missing := need - names:
    raise SystemExit(f"wheel misses the ctypes layer files {sorted(missing)}: {sorted(names)}")
pyo3 = [n for n in names if n.startswith("pyrmathorbit/_native_pyo3.") and n.endswith(".so")]
if pyo3 != ["pyrmathorbit/_native_pyo3.abi3.so"]:
    raise SystemExit(f"wheel has no abi3 pyo3 module pyrmathorbit/_native_pyo3.abi3.so: {sorted(names)}")
print(f"wheel {sys.argv[1]}: {len(names)} files, pyo3 module {pyo3[0]}, C library in pyrmathorbit/_lib/")
PYCODE
python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index --force-reinstall "${WHEELS[0]}"
GATE_ROOT="$PWD"
(cd target/wheel-venv && env -u RICEMATH_ORBIT_LIB -u PYTHONPATH bin/python -I -c \
  'import pathlib, sys, pyrmathorbit; p = pathlib.Path(pyrmathorbit.__file__).resolve(); assert "site-packages" in p.parts, p; m = sys.modules["pyrmathorbit._native_pyo3"]; assert pyrmathorbit.BACKEND == m.__name__ and pyrmathorbit.stumpff_c2.__wrapped__ is m.stumpff_c2, pyrmathorbit.BACKEND; print("pyrmathorbit from", p, "module in use", m.__name__, m.__file__)')
(cd target/wheel-venv && env -u RICEMATH_ORBIT_LIB -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 RICEMATH_ORBIT_PYO3=1 \
  RICEMATH_ORBIT_RESULTS="$GATE_ROOT/target/python/fixture_results.tsv" \
  bin/python -m pytest -q -p no:cacheprovider "$GATE_ROOT/python/tests/test_replay.py" \
  "$GATE_ROOT/python/tests/test_import_fallback.py")

step "Python: pyo3 module pyrmathorbit._native_pyo3 (python/pyo3): fmt, clippy, build, tests"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --all-targets -- -D warnings
cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml
mkdir -p target/pyo3-site/pyrmathorbit/_lib
cp -f python/pyrmathorbit/*.py python/pyrmathorbit/*.pyi target/pyo3-site/pyrmathorbit/
cp -f capi/include/ricemath_orbit.h target/pyo3-site/pyrmathorbit/_lib/
cp -f python/pyo3/target/release/lib_native_pyo3.so target/pyo3-site/pyrmathorbit/_native_pyo3.abi3.so
PYTHONPATH=target/pyo3-site PYTHONDONTWRITEBYTECODE=1 RICEMATH_ORBIT_PYO3=1 \
  RICEMATH_ORBIT_LIB="$PWD/target/release/libricemath_orbit_capi.so" \
  python3 -m pytest -q -p no:cacheprovider -rs python/tests/test_pyo3_errors.py \
  python/tests/test_pyo3_parity.py

step "Python: keep.rs lists every exported C function (gen_keep.py --check)"
python3 -I tools/gen_keep.py --check

step "Python: source package holds the sources and no built library; install it and replay"
rm -rf target/sdist-out
(cd python && maturin sdist --out ../target/sdist-out)
python3 -I - target/sdist-out <<'PYCODE'
import pathlib
import sys
import tarfile

archives = sorted(pathlib.Path(sys.argv[1]).glob("pyrmathorbit-*.tar.gz"))
if len(archives) != 1:
    raise SystemExit(f"source package: expected one archive, found {archives}")
with tarfile.open(archives[0]) as tar:
    names = [m.name.split("/", 1)[1] for m in tar.getmembers() if "/" in m.name]
banned = (".so", ".dylib", ".dll", ".a", ".lib", ".pyd")
bad = [n for n in names if n.endswith(banned)]
if bad:
    raise SystemExit(f"source package holds built files: {bad}")
if any(n.startswith("pyrmathorbit/_lib/") for n in names):
    raise SystemExit("source package holds pyrmathorbit/_lib/")
required = ("Cargo.toml", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs",
            "capi/Cargo.toml", "capi/src/lib.rs", "capi/include/ricemath_orbit.h",
            "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
            "python/pyo3/src/keep.rs")
missing = [r for r in required if r not in names]
if missing:
    raise SystemExit(f"source package misses {missing}")
print(f"source package {archives[0].name}: {len(names)} files, no built library")
PYCODE
bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv

step "Python: free-threaded feature checks with the normal Python (cargo check)"
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --no-default-features --features free-threaded

step "Perl: perl -c and podchecker (perl/)"
while IFS= read -r -d '' f; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if out=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$out"
      if printf '%s\n' "$out" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then exit 1; fi
    else
      printf '%s\n' "$out"
      exit 1
    fi
  fi
done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0)

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
find perl -type f -print0 | xargs -0 perl -e '
  use strict;
  use warnings;
  my $bad = 0;
  while (<>) {
    if (/\#\#\s*no\s+critic\b/ &&
        !/\#\#\s*no\s+critic\s+\(\w+(?:::\w+)+\)\s+--\s+\S/) {
      print STDERR "$ARGV:$.: a no critic exception needs a policy and reason\n";
      $bad = 1;
    }
    close ARGV if eof;
  }
  exit $bad;
'
# perlcritic runs in tools/lint.sh (the lint step of tools/gate.d/60-lint.sh).

step "Perl: perltidy -st shows no change"
while IFS= read -r -d '' f; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0)

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-orbit-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-orbit-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_ORBIT_LIB="$PWD/target/release/libricemath_orbit_capi.so" RICEMATH_ORBIT_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball smoke test"
RICEMATH_ORBIT_LIB="$PWD/target/release/libricemath_orbit_capi.so" prove -I perl/lib perl/t/21-dist.t

step "R: generated files match the C header (r/)"
python3 -I r/data-raw/gen_wrappers.py --check

step "R: install the package and run testthat (r/)"
cargo build --offline --locked $J --release -p ricemath-orbit-capi
mkdir -p target/r target/r-lib
cargo run --offline --locked $J --quiet -p ricemath-orbit-wasm --example fixture_results > target/r/fixture_results.tsv
r_build=$(mktemp -d "$PWD/target/r/build.XXXXXX")
cp -R r/. "$r_build/"
cp capi/include/ricemath_orbit.h capi/include/ricemath_orbit_uncertain.h "$r_build/src/"
RICEMATH_ORBIT_LIBDIR="$PWD/target/release" R CMD INSTALL --no-test-load --library="$PWD/target/r-lib" "$r_build"
R_LIBS="$PWD/target/r-lib" RICEMATH_ORBIT_RESULTS="$PWD/target/r/fixture_results.tsv" \
  Rscript -e 'library(testthat); r <- as.data.frame(test_dir("r/tests/testthat", package = "ricemathorbit", load_package = "installed", reporter = "summary", stop_on_failure = FALSE)); if (sum(r$failed) > 0 || any(r$error)) quit(status = 1); if (sum(r$passed) < 100) quit(status = 1)'

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
python3 -I - <<'PYCODE'
import pathlib
import re
for path in pathlib.Path("matlab").rglob("*.m"):
    for line in path.read_text().splitlines():
        if "mh:ignore_style" in line and not re.search(r"mh:ignore_style\s+--\s+\S", line):
            raise SystemExit(f"{path}: style exception needs a reason")
        if "pragma Justify" in line and not re.search(r'Justify\([^,]+,\s*"[^"]+",\s*"[^"\s][^"]*"\);', line):
            raise SystemExit(f"{path}: metric exception needs a reason")
PYCODE
for tool in mh_style mh_lint mh_metric; do
  if "$tool" --help | grep -q -- --ci; then "$tool" --single --ci matlab/; else "$tool" --single matlab/; fi
done
step "MATLAB: MEX gateway C lint"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
M_SYS=$(mkoctfile -p OCTINCLUDEDIR)
M_WARN="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla"
gcc -std=c99 $M_WARN -fanalyzer $M_INC -isystem "$M_SYS" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_WARN $M_INC -isystem "$M_SYS"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_INC -I "$M_SYS" --config-exclude="$M_SYS" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-orbit-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_orbit_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_orbit_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-orbit-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_ORBIT_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly \
  --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
  --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'PYCODE'
import pathlib
import re
for path in pathlib.Path("excel").rglob("*"):
    if path.suffix not in {".ts", ".js", ".mjs"}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if "eslint-disable" in line and not re.search(
            r"// eslint-disable-next-line [@\w/.-]+(?:,\s*[@\w/.-]+)* -- \S", line
        ):
            raise SystemExit(f"{path}:{number}: eslint-disable needs a rule and -- <reason>")
PYCODE
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests

prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else
  echo "SKIPPED: excel/manifest.xml is not present"
fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_ORBIT_WASM="$PWD/target/wasm/ricemath_orbit_wasm.wasm" \
  RICEMATH_ORBIT_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
  node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "SKIPPED: excel/tools/addin.mjs is not present"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
XLL_START=$SECONDS
cargo $XLL_CARGO_PLUS build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-orbit-capi
echo "XLL static library: $((SECONDS - XLL_START)) s"

step "XLL: cross build with -Werror"
XLL_START=$SECONDS
mkdir -p target/xll
NATIVE=$(cargo $XLL_CARGO_PLUS rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-orbit-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$NATIVE" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_orbit_capi.a"
# Keep the compiler runtime in each binary so Wine needs no MinGW runtime DLLs.
$XLL_CC $XLL_FLAGS -static -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_orbit.xll
$XLL_CC $XLL_FLAGS -static excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
echo "XLL cross build: $((SECONDS - XLL_START)) s"

step "XLL: clang-tidy and cppcheck"
XLL_START=$SECONDS
XLL_SYS="$(dirname "$($XLL_CC -print-file-name=libkernel32.a)")/../include"
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYS"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
echo "XLL lint: $((SECONDS - XLL_START)) s"

step "XLL: UDF harness under wine"
XLL_START=$SECONDS
cargo run --offline --locked $J --quiet -p ricemath-orbit-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_orbit.xll target/xll/fixture_results.tsv tests/fixtures
echo "XLL wine harness: $((SECONDS - XLL_START)) s"

step "Ada: Alire description and owner metadata"
python3 - <<'PYCODE'
import pathlib
import tomllib

manifest = tomllib.loads(pathlib.Path("ada/alire.toml").read_text())
assert manifest["name"] == "ricemath_orbit"
assert 0 < len(manifest["description"]) <= 72
assert "\n" not in manifest["description"]
assert "https://ricemath.com/orbit" in manifest["long-description"]
assert manifest["website"] == "https://ricemath.com/orbit"
assert manifest["authors"] == ["Kevin J. Rice"]
assert manifest["maintainers"] == ["Kevin J. Rice <info@ricemath.com>"]
assert manifest["maintainers-logins"] == ["justanyone"]
assert manifest["licenses"] == "MIT OR Apache-2.0"
assert manifest["tags"] and all(isinstance(tag, str) for tag in manifest["tags"])
PYCODE

step "Ada: AUnit, public API page, checked example and line diagnostic"
require_tool gprbuild
mkdir -p target/ada
RICEMATH_ORBIT_BUILD_DIR="$PWD/target/ada" gprbuild -p -j2 -P ada/tests/ricemath_orbit_tests.gpr
timeout 60 target/ada/tests/test_runner

step "Fortran: fpm tests (fixture replay, TLE and SGP4 tables, plain API) and example over the C library"
require_tool gfortran
require_tool fpm
test -s target/release/libricemath_orbit_capi.a || cargo build --offline --locked $J --release -p ricemath-orbit-capi
mkdir -p target/fortran/lib
cp -f target/release/libricemath_orbit_capi.a target/fortran/lib/
(cd fortran && timeout 300 fpm test --flag "-std=f2018 -Wall" --link-flag "-L$PWD/../target/fortran/lib")
(cd fortran && timeout 120 fpm run --example orbit_example --flag "-std=f2018 -Wall" --link-flag "-L$PWD/../target/fortran/lib" > ../target/fortran/example.actual)
grep -q '^true anomaly (rad):  1.086653$' target/fortran/example.actual
(cd fortran && timeout 120 fpm run --example three_body_example --flag "-std=f2018 -Wall" --link-flag "-L$PWD/../target/fortran/lib" > ../target/fortran/three_body.actual)
while IFS= read -r line; do grep -qxF -- "$line" fortran/README.md || fail "fortran/README.md lacks example output: $line"; done < target/fortran/three_body.actual

step "COBOL: generated files are current; replay of tests/data, TLE and uncertain-number tests over the C library"
require_tool cobc
cobc --version | head -n 1 | grep -Eq 'GnuCOBOL\) ([3-9]|[1-9][0-9])\.' || fail "cobc must be GnuCOBOL 3 or later"
test -s target/release/libricemath_orbit_capi.a || cargo build --offline --locked $J --release -p ricemath-orbit-capi
python3 -I cobol/tools/gen_cobol.py --check
python3 -I cobol/tools/gen_cobol_u.py --check
python3 -I cobol/tools/gen_cobol_page.py --check
mkdir -p target/cobol/lib
cp -f target/release/libricemath_orbit_capi.a target/cobol/lib/
python3 -I cobol/tools/gen_cobol.py --cases target/cobol/cases.dat
python3 -I cobol/tools/gen_cobol_tle.py target/cobol/tle.dat
python3 -I cobol/tools/gen_cobol_u.py --cases target/cobol/ucases.dat
for prog in REPLAY TLETEST UREF; do
  cobc -x -free -Wall -I cobol/copybooks -o "target/cobol/$prog" "cobol/tests/$prog.cob" \
    target/cobol/lib/libricemath_orbit_capi.a -lm -ldl -lpthread
  timeout 120 "target/cobol/$prog" | tee "target/cobol/$prog.out"
  grep -q 'PASSED' "target/cobol/$prog.out"
done
cobc -x -free -Wall -I cobol/copybooks -o target/cobol/uex cobol/example/UEXAMPLE.cob \
  target/cobol/lib/libricemath_orbit_capi.a -lm -ldl -lpthread
timeout 60 target/cobol/uex > target/cobol/example.actual
grep -q 'COBOL UEXAMPLE PASSED' target/cobol/example.actual
cobc -x -free -Wall -I cobol/copybooks -o target/cobol/example cobol/example/EXAMPLE.cob \
  target/cobol/lib/libricemath_orbit_capi.a -lm -ldl -lpthread
timeout 60 target/cobol/example > target/cobol/page-example.actual
while IFS= read -r line; do grep -qxF -- "$line" cobol/README.md || fail "cobol/README.md lacks example output: $line"; done < target/cobol/page-example.actual
cobc -x -free -Wall -I cobol/copybooks -o target/cobol/threebody cobol/example/THREEBODY.cob \
  target/cobol/lib/libricemath_orbit_capi.a -lm -ldl -lpthread
timeout 60 target/cobol/threebody > target/cobol/threebody.actual
while IFS= read -r line; do grep -qxF -- "$line" cobol/README.md || fail "cobol/README.md lacks three-body example output: $line"; done < target/cobol/threebody.actual

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
