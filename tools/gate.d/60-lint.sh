# Gate step of the lint of the languages other than Rust and Python. Sourced by tools/gate.sh.
step "Lint of the other languages: sh tools/lint.sh --all"
sh tools/lint.sh --all
