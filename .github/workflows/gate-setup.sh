#!/usr/bin/env bash
# Network provisioning belongs here; the gate itself stays offline.
set -euo pipefail
cd "$(dirname "$0")/../.."
# Use one archive snapshot to fix all Ubuntu package versions.
APT_SNAPSHOT=20261214T000000Z
sudo apt-get --snapshot "$APT_SNAPSHOT" update
sudo apt-get --snapshot "$APT_SNAPSHOT" install -y build-essential clang-tidy cppcheck gcc-mingw-w64-x86-64 \
  libffi-platypus-perl octave-dev libperl-critic-perl libtest2-suite-perl \
  octave openjdk-25-jdk-headless dotnet-sdk-10.0 perltidy wine wine64 python3-dev python3-pip python3-venv r-base r-cran-testthat
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
python3 -m pip install --user --break-system-packages \
  ruff==0.17.6 pytest==9.2.0 miss_hit==0.9.44 maturin==1.16.0 pyright==1.1.414
# Office.js lint and type tools are installed outside the checkout.
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
npm install --prefix "$JS_TOOLS" --no-audit --no-fund \
  eslint@9.39.5 prettier@3.10.1 typescript@5.9.3 typescript-eslint@8.74.0 @types/node@22.20.7
export GOFLAGS='-p=2'
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
cargo fetch --locked
cargo fetch --locked --manifest-path capi/Cargo.toml
cargo fetch --locked --manifest-path python/pyo3/Cargo.toml
