# Release 0.1.0 checklist for the owner

Release preparation only: nothing has been published or tagged. `publish = false` remains in place.

1. Review the package contents below. Fixtures are about 1 MB; decide whether to include them.
2. Remove `publish = false` from `Cargo.toml` when ready for the first publish.
3. Run `tools/gate.sh`; require exit status 0 and the final line `GATE GREEN`.
4. Run `cargo package --offline --locked --list` on the clean release checkout and review the list again.
5. Run `cargo publish --dry-run` and review the result.
6. Run `cargo publish` for the first publish.
7. Tag the published commit `v0.1.0`.

## Points still open from PLAN.md

- Tolerance factors `k` were set by function kind (C13), not measured by a float mirror of the methods.
  The implemented functions now pass their fixture tolerances; the seed's missing-code item is resolved.
- Route S numerical integration covers propagation arcs up to 2 radians of mean motion and
  `abs(dt) <= 2` (7 cases, 42 rows). Longer arcs use the element route.
- No comparison with poliastro, Vallado examples or another astrodynamics package.
- MSRV 1.85 is declared and checked by clippy's `incompatible_msrv`, but no 1.85 toolchain build is recorded.
- No CI workflow; adding one remains an owner step.
- Speed is not measured.

## Package contents

Captured with `cargo package --offline --locked --list --allow-dirty`, with publishing disabled.

Both `tests/fixtures/` and `tools/` **are included** in this package list. The fixture files total
651,702 bytes (about 1 MB). The owner decides whether the published package should include them.

- `.cargo/config.toml`
- `.cargo_vcs_info.json`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `Cargo.toml.orig`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-dfcabc6c12f44b7bba9082eb22e6c57e.md`
- `examples/validation_report.rs`
- `rust-toolchain.toml`
- `spec/anomaly.yaml`
- `spec/classical.yaml`
- `spec/equinoctial.yaml`
- `spec/j2.yaml`
- `spec/kepler.yaml`
- `spec/lambert.yaml`
- `spec/maneuver.yaml`
- `spec/propagate.yaml`
- `spec/stumpff.yaml`
- `src/anomaly.rs`
- `src/classical.rs`
- `src/equinoctial.rs`
- `src/error.rs`
- `src/float.rs`
- `src/j2.rs`
- `src/kepler.rs`
- `src/lambert.rs`
- `src/lib.rs`
- `src/maneuver.rs`
- `src/propagate.rs`
- `src/stumpff.rs`
- `src/types.rs`
- `src/vector.rs`
- `tests/anomaly.rs`
- `tests/classical.rs`
- `tests/common/mod.rs`
- `tests/equinoctial.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/values.tsv`
- `tests/fixtures/values_f32.tsv`
- `tests/fixtures.rs`
- `tests/j2.rs`
- `tests/kepler.rs`
- `tests/lambert.rs`
- `tests/maneuver.rs`
- `tests/propagate.rs`
- `tests/replay_guard.rs`
- `tests/stumpff.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
