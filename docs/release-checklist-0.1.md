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

## crates.io package

The `include` key of `Cargo.toml` sets the files of the crates.io package. The gate step
`crates.io package: file list and size` fails on a path outside the list, on a missing required file
and on an archive larger than 5000000 bytes. Its output line on this repository:

    crates.io package: 105 files, archive 674155 bytes

Extra paths (outside `src/`, `tests/` and `examples/`; tuple `EXTRA` of the gate step) and the test that
reads each:

- `docs/guide/**`: `tests/doc_examples.rs` (`include_str!` of the pages, `read_dir` of the folder).
- `docs/sverif/report.md`, `docs/sverif/followups.md`: `tests/sverif.rs` (`include_str!`).
- `spec/**`: `tests/sverif.rs` (`read_dir` of `spec`).
- `python/tests/test_replay.py`, `capi/tests/replay.rs`: `tests/sverif.rs` (`include_str!`).
- `tools/lint/check_fn_docs.py`: `tests/fn_docs.rs` (runs the script).

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io, crate `ricemath-orbit`, Settings, Trusted Publishing: add repository
   `ricemath/ricemath-orbit-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub, repository settings, Environments: add the environment `crates-io` with required reviewers.
3. Later versions: set `version` in `Cargo.toml`, then push the tag `v<version>`. The workflow
   `.github/workflows/release.yml` publishes nothing for a version that is on crates.io.

Proof of the packed files (run once, not a gate step): `cargo package --allow-dirty --offline`, then
`cargo test --offline` in a copy of `target/package/ricemath-orbit-0.1.0/` in a temporary folder outside
the repository. Last line of each command:

- `cargo package --allow-dirty --offline`: NOT RUN YET (the authoring session could not start `cargo`
  outside the gate).
- `cargo test --offline` in the copy: NOT RUN YET.
