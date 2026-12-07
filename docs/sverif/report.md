# SVERIF-2 report: release 0.1 against docs/sverif/dod.md

Base commit dcedaabb88be79ab9d5c328b13c6d8511dcb112e. Date 2026-12-06. The earlier run checked only part of dod.md. This continuation audits binding replay tests and public documentation (D5–D7). Historical results below are retained with their limitations; the audit does not turn parity evidence into independent accuracy evidence.

- `tools/sverif/fresh_points.py` made `tests/sverif/generated/fresh_points.tsv`: 74 rows for 11
  scalar functions (6 anomaly conversions, `eccentric_from_mean`, `stumpff_c2`, `stumpff_c3`,
  `plane_change`, `combined_plane_change`). Inputs are in the main range, near the ends of the ranges
  (e near 1e-8 and near 1, E near pi, psi near 4 pi^2 and below -50, angle near 0 and pi) and on both sides of
  the psi = 0 regime change. No input row equals a row of `tests/fixtures/` after rounding to f64 or f32
  (the script draws again on a match). Oracle values come from `tools/oracle/formulas.py` route O.
- `tests/sverif.rs`: replays the fresh file for f64 and f32 with the route O rule of
  `tests/common/mod.rs` (`common::replay` reads only `tests/fixtures/`, so the rule is repeated in the
  test file), plus 6 edge tests (invalid `e`, NaN inputs, exact Stumpff values at 0, zero and pi plane
  change, Hohmann with equal radii, anomaly round trips).
- `cargo test --offline --test sverif`: 8 passed, 0 failed, 0 ignored.
- `cargo test --offline --test sverif -- --ignored`: no ignored test (no finding of grade C, D or F).
- Historical stub search: `grep -rnE 'todo!|unimplemented!|panic!' src/` found one line, `src/kepler.rs:519`
  (`panic!("no result")`); inspection now confirms the panic is inside test code: `#[cfg(test)] mod tests` starts at line 469, and `newton_step_below_the_bracket_becomes_the_midpoint` starts at line 514. It is a failed-test diagnostic, not a production stub.
- Docs: `python3 -I tools/lint/check_fn_docs.py` prints `public function rustdoc sections: ok`.
- Review fixes verified: rustfmt, focused Clippy with `-D warnings`, Vulture, Refurb and Ruff pass. The generator uses 60-digit `workdps`, list copies and the existing string tolerance directly. Protected source paths match the base; all 114 checklist ids appear below.

- Regeneration is SKIPPED: mpmath is unavailable and no cached wheel was found. No network was used; the retained TSV comes from the earlier run.
- scipy was not installed in the earlier run; no download was tried (no network is granted to this row). The fresh points
  need route O only, so the script stubs the scipy import of `formulas.py`; route S and route X were not run.
- The earlier oracle run used mpmath 1.3.0 and numpy 2.3.5; PROVENANCE.md pins 1.4.1 and 2.5.5. The oracle formulas used are
  plain mpmath at 60 digits.
- Upstream code (route X, `--upstream-src`): no copy found. SKIPPED. `upstream` is `-` in every row.
- `cargo public-api`: not installed. SKIPPED. `cargo llvm-cov`: installed but not run (coverage is not
  correctness evidence). SKIPPED.

- Gate rerun: Rust/C/Go/wasm/Python/Perl/Octave/Excel tests and XLL build/lint pass. XLL runtime is SKIPPED: `bash tools/gate.sh` exits 1 at `XLL: UDF harness under wine`;
  Wine reports `Read-only file system` creating its server directory, even with local runtime/temp overrides.
- With resolved run-local TMPDIR: Octave package test 1/1, Octave replay 11281 rows, Python 11305 tests, Perl 783 tests and Excel 71 tests pass.
  A Wine harness retry with private `target/sverif-runtime` as `XDG_RUNTIME_DIR` also exits 1: `Read-only file system`. `GATE GREEN` was not reached; the runtime check needs a writable Wine environment.

## Findings

- F1, grade B: SKIPPED statements. Every statement marked SKIPPED in the table was not checked in this
  session (time budget), or lacks a tool or source (upstream inventory, public-api, scipy, Wine runtime write access). D5 replay tests have now been read; the concrete gaps are inventoried below. Proof: the table below.

- F2, grade B: replay coverage is incomplete for the C ABI (27 exported operations), Go pure vector helpers and convergence/error fallback paths. Full inventories and non-replay evidence are below.
- F3, grade B: all 55 core free-function docs lack local citation provenance and an explicit f32 computation rule; shared binding guides also contain stale or incomplete statements. Units/domains and inherited conventions are assessed below.

## Statements

| Ids | Result | Evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14, D1.15, D1.16, D1.17, D1.18, D1.19, D1.20, D1.21, D1.22, D1.23, D1.24 | SKIPPED | spec/API signatures not compared; calls in tests/sverif.rs compile; gate checks 18 specs and 49 implemented functions, without an upstream inventory |
| D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D2.17 | SKIPPED | fresh O covers 11 scalar functions in both precisions; Fresh X unavailable; remaining functions and full statements not checked |
| D2.18, D2.19, D2.20, D3.1, D3.2, D3.3, D3.4, D3.5, D3.6, D3.7, D3.8, D3.9, D3.10, D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.17, D3.18, D3.19, D3.20, D3.21, D3.22, D4.1, D4.2, D4.3, D4.4, D4.5, D4.6, D4.7, D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D4.16, D4.17, D4.18, D4.19, D4.20, D4.21, D4.22 | SKIPPED | not checked |
| D5.1–D5.13 | CHECKED WITH GAPS | Binding inventory below distinguishes replay, spot tests, unavailable errors, named wrappers and transport parity. Fresh independent binding points remain absent. |
| D6.1 | CHECKED WITH GAPS | All 55 core public free-function docs read; per-function table below. Shared item and binding doc limitations are explicit. |
| D6.2–D6.5 | CHECKED WITH GAPS | Examples and doc-contract inspection below; section headings alone do not establish completeness. Citation and precision statements are missing per function. |
| D7.1–D7.5 | CHECKED WITH GAPS | Oracle provenance, parity dependence, tolerance rules, missing error cases and skips reviewed below; no new independent oracle generation is claimed. |
| D7.6, D7.7 | CHECKED | Three new audit tests run below one minute; only report/tests and the required worker note changed. No board access or Petri change. Checklist structure retained. |
| D7.8 | BLOCKED (environment) | Final full gate exits 1 at the XLL Wine harness: wineserver cannot create `/run/user/1000/wine/server-802-16805ac` (read-only file system). All preceding stages pass; `GATE GREEN` is not reached. |

SVERIF: B 2026-12-06 dcedaabb88be79ab9d5c328b13c6d8511dcb112e

## Binding replay audit (D5)

Read `capi/tests/replay.rs` (`replay`, `input_checks`),
`capi/tests/mutants_1_branch.rs` (both tests), Go's module replay adapters in
`go/*_test.go`, `go/cgo/orbitcgo_test.go`, all five `python/tests/test_*.py`,
and `wasm/tests/replay.mjs`. D5's base includes these five surfaces; the additional
Perl, MATLAB/Octave and Excel surfaces present here are included below too.
Names in the inventory use Rust spelling; C adds `rm_orbit_` and optional `_f32`,
Go uses exported CamelCase (constructors `NewHohmann`, `NewJ2Rates`, `NewLambert`),
and wasm exposes snake-case `call` plus CamelCase members.

“None” means no missing numerical function within the stated surface/precision;
it does not mean every error path or metadata helper is replayed.

| Surface / replay | Functions missing from replay | Error variants missing from replay | Evidence / limits |
|---|---|---|---|
| C ABI replay | `classical_to_delaunay`, `delaunay_to_classical`, `flight_path_angle`, `radius_at_true`, `speed_at_true`, `true_at_radius`, `mean_longitude_from_true`, `eccentric_longitude_from_mean`, `true_longitude_from_mean`, `nodal_period`, `apsidal_period`, `sun_synchronous_semi_major_axis`, `time_of_flight`, `true_at_time`, `lambert_multi`, `lambert_min_energy`, `lambert_parabolic_time`, `departure_delta_v`, `phasing`, `rendezvous_phase_angle`, `propagate_j2_secular`, `add`, `sub`, `scale`, `dot`, `cross`, `norm` | `NoConvergence`, `Panic`, `UnknownError`; `NullPointer` is in `input_checks`, not fixture replay | `capi/tests/replay.rs`: 28 functions, 2791 f64 and 2776 f32 rows; bits, entire detail and unchanged output markers. All 27 listed omissions apply to both precisions. |
| C branch spot tests | All except `lambert_multi` (f64 only); no f32 branch call | All except `InvalidInput` | `branch_zero_and_one_match_core` compares both velocity arrays with core, selects both branches; `branch_out_of_range_is_invalid_input` tests 2, -1, i32 extremes and argument position 6 / field `right_branch`. Does not close fixture-replay gaps. |
| Go pure replay | `add`, `sub`, `scale`, `dot`, `cross`, `norm` | `NoConvergenceError` | Module replay adapters cover all 49 specified functions in float32/float64, original fixtures plus supplemental `tests/data/`. `TestAddSubScaleDotCrossNorm` spot-checks all six helpers in both types. `TestErrors` constructs all three typed errors and checks Error/Is/As, but that is not a solver replay of NoConvergence. |
| Go cgo agreement | None of its 28 exposed operations | `NoConvergenceError`; no C NullPointer/Panic/UnknownError case | `TestFixtureAgreement` compares both implementations with O bounds in both precisions; cross-implementation difference permits 2*bound, not bit identity. `TestInvalidInputAgreement` injects NaN in numeric fields; `TestConcurrentCalls` mixes valid/invalid f64 calls in eight workers. |
| Python ctypes replay | None (55, both precisions) | `NoConvergenceError`, `NullPointerError`, `PanicError`, `UnknownError`, `LibraryNotFoundError` | `test_fixture_rows_replay` compares all status/field/output bits; `test_every_function_covered` requires every name per precision. Outside replay, `test_vector_null_detail` exercises NullPointer and `test_missing_library` exercises LibraryNotFoundError; no induced NoConvergence/Panic/UnknownError. Parts 1/2 also compare reason and argument position; `test_threads_equal_serial` compares eight threads with serial calls. |
| wasm raw call replay | None (55, both precisions) | `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`, `BAD_CALL` | Every native R row matches status, input field and output bits. Panic is a wasm trap, not an OrbitError, per docs. Named wrapper probes cover only `trueFromEccentric`, `hohmann`, `cross`; all other named wrappers lack replay invocation here (enumerated below). |
| Perl FFI replay | None (55, both precisions) | `NoConvergence`, `NullPointer`, `Panic`, `UnknownError` | `perl/t/10-replay.t` and `perl/t/lib/Replay.pm`: all names required in each precision, status/detail/bits compared; malformed transport and wrong expected bits/field/position are rejected. |
| MATLAB/Octave replay | None (55, both precisions) | `no_convergence`, `null_pointer`, `panic`, `unknown_error` | `matlab/tests/test_replay.m`: all catalog names required; status, result bits, field, reason/display consistency. Throwing form checked in error mode. Generated catalog/header packing is shared, so inventory is not an independent ABI declaration. |
| Excel Office.js replay | None of its 55 f64 custom functions; f32 is not exposed | `NoConvergence`, `NullPointer`, `Panic`, `UnknownError` | `excel/tests/replay.test.ts`: every f64 R row, all exported functions seen, custom-function registration checked. InvalidInput/NoValue collapse to #NUM!, other failures to #VALUE!: detail/category preservation is not claimed. |
| Excel XLL replay | None of its 55 f64 UDFs in the harness inventory; f32 is not exposed | `NoConvergence`, `NullPointer`, `Panic`, `UnknownError` | `excel-xll/tests/replay.c`: every successful UDF must be seen; missing symbols may initially be skipped but `missing_valid` fails them. f32 rows explicitly bypassed. Errors compare Excel #NUM!/#VALUE!, not original field/reason. Runtime execution is subject to D7.8. |

Go cgo intentionally has no wrappers for the 27 functions named in the C ABI
replay gap row. `go/cgo/doc.go` lists them as pure-Go-only; these are absent API,
not untested cgo exports. No pyo3 or SIMD surface is present.

The wasm named-wrapper replay omissions are: `eccentric_from_true`, `mean_from_eccentric`, `true_from_hyperbolic`, `hyperbolic_from_true`, `mean_from_hyperbolic`, `classical_to_state`, `state_to_classical`, `classical_to_delaunay`, `delaunay_to_classical`, `flight_path_angle`, `radius_at_true`, `speed_at_true`, `true_at_radius`, `equinoctial_to_state`, `state_to_equinoctial`, `classical_to_equinoctial`, `equinoctial_to_classical`, `mean_longitude_from_true`, `eccentric_longitude_from_mean`, `true_longitude_from_mean`, `j2_rates`, `sun_synchronous_inclination`, `nodal_period`, `apsidal_period`, `sun_synchronous_semi_major_axis`, `eccentric_from_mean`, `hyperbolic_from_mean`, `true_from_parabolic_mean`, `parabolic_mean_from_true`, `true_from_mean`, `time_of_flight`, `true_at_time`, `lambert`, `lambert_multi`, `lambert_min_energy`, `lambert_parabolic_time`, `bielliptic`, `plane_change`, `combined_plane_change`, `departure_delta_v`, `phasing`, `rendezvous_phase_angle`, `universal_anomaly`, `propagate`, `propagate_j2_secular`, `stumpff_c2`, `stumpff_c3`, `add`, `sub`, `scale`, `dot`, `norm`. Their raw `call` paths are replayed.

Metadata coverage is narrower than numerical replay (D5.3, D5.6, D5.13):
C replay invokes `rm_orbit_error_kind`, but not `rm_orbit_error_kind_name` or
`rm_orbit_version`. The wasm replay invokes `load` and thereby reads version,
function names, memory and raw transport exports; it does not assert the version,
STATUS constants, unknown function name/number, wrong arity, oversized allocation,
or result clearing after failure. Python part 1 checks version and signatures;
its example test checks the documented export table. Go `TestVersionAndModule`
checks the pure-Go version; the cgo agreement suite has no version assertion.
C per-call null detail and untouched output are checked; C concurrency belongs to
the separate C thread test, not `replay.rs`. These observations do not certify
all source-level write ordering or every possible cross-call sequence.

## Public documentation audit (D6)

Read each of the 55 free-function rustdoc blocks below, not just their headings.
`Yes` records a stated unit/domain; `Via` records an explicit link or enclosing
crate/module convention, rather than a fully repeated local statement.
`No` under citation means no source/read/locator provenance in that function's
rustdoc (a formula or See also link is not a citation). Specs and README do
record citations separately. `No` under f32 means no explicit per-function
computation/rounding rule. Mentions of f32::PI, overflow or result type alone
do not state whether intermediates use f32 or f64. No published-f64-coefficient
exception is identified by these docs; its absence is not evidence that one applies.

| Function | Units | Range | Citation | f32 computation rule | Rustdoc source |
|---|---|---|---|---|---|
| `true_from_eccentric` | Yes | Yes | No | No | `src/anomaly.rs:88` |
| `eccentric_from_true` | Yes | Yes | No | No | `src/anomaly.rs:124` |
| `mean_from_eccentric` | Yes | Yes | No | No | `src/anomaly.rs:161` |
| `true_from_hyperbolic` | Yes | Yes | No | No | `src/anomaly.rs:201` |
| `hyperbolic_from_true` | Yes | Yes | No | No | `src/anomaly.rs:239` |
| `mean_from_hyperbolic` | Yes | Yes | No | No | `src/anomaly.rs:283` |
| `classical_to_state` | Yes | Yes | No | No | `src/classical.rs:78` |
| `state_to_classical` | Yes | Yes | No | No | `src/classical.rs:159` |
| `classical_to_delaunay` | Yes | Yes | No | No | `src/classical.rs:285` |
| `delaunay_to_classical` | Yes | Yes | No | No | `src/classical.rs:352` |
| `flight_path_angle` | Yes | Yes | No | No | `src/classical.rs:412` |
| `radius_at_true` | Yes | Yes | No | No | `src/classical.rs:434` |
| `speed_at_true` | Yes | Yes | No | No | `src/classical.rs:457` |
| `true_at_radius` | Yes | Yes | No | No | `src/classical.rs:481` |
| `equinoctial_to_state` | Yes | Yes | No | No | `src/equinoctial.rs:118` |
| `state_to_equinoctial` | Yes | Yes | No | No | `src/equinoctial.rs:173` |
| `classical_to_equinoctial` | Yes | Yes | No | No | `src/equinoctial.rs:252` |
| `equinoctial_to_classical` | Yes | Yes | No | No | `src/equinoctial.rs:317` |
| `mean_longitude_from_true` | Yes | Yes | No | No | `src/equinoctial.rs:360` |
| `eccentric_longitude_from_mean` | Via | Via | No | No | `src/equinoctial.rs:386` |
| `true_longitude_from_mean` | Via | Via | No | No | `src/equinoctial.rs:435` |
| `j2_rates` | Yes | Yes | No | No | `src/j2.rs:96` |
| `sun_synchronous_inclination` | Yes | Yes | No | No | `src/j2.rs:149` |
| `nodal_period` | Via | Via | No | No | `src/j2.rs:200` |
| `apsidal_period` | Via | Via | No | No | `src/j2.rs:237` |
| `sun_synchronous_semi_major_axis` | Via | Via | No | No | `src/j2.rs:274` |
| `eccentric_from_mean` | Yes | Yes | No | No | `src/kepler.rs:131` |
| `hyperbolic_from_mean` | Yes | Yes | No | No | `src/kepler.rs:196` |
| `true_from_parabolic_mean` | Yes | Yes | No | No | `src/kepler.rs:246` |
| `parabolic_mean_from_true` | Yes | Yes | No | No | `src/kepler.rs:282` |
| `true_from_mean` | Yes | Yes | No | No | `src/kepler.rs:333` |
| `time_of_flight` | Via | Yes | No | No | `src/kepler.rs:410` |
| `true_at_time` | Via | Via | No | No | `src/kepler.rs:455` |
| `lambert` | Yes | Yes | No | No | `src/lambert.rs:285` |
| `lambert_multi` | Yes | Yes | No | No | `src/lambert.rs:328` |
| `lambert_min_energy` | Yes | Yes | No | No | `src/lambert.rs:480` |
| `lambert_parabolic_time` | Yes | Yes | No | No | `src/lambert.rs:513` |
| `hohmann` | Yes | Yes | No | No | `src/maneuver.rs:107` |
| `bielliptic` | Yes | Yes | No | No | `src/maneuver.rs:166` |
| `plane_change` | Yes | Yes | No | No | `src/maneuver.rs:227` |
| `combined_plane_change` | Yes | Yes | No | No | `src/maneuver.rs:267` |
| `departure_delta_v` | Yes | Yes | No | No | `src/maneuver.rs:303` |
| `phasing` | Yes | Yes | No | No | `src/maneuver.rs:347` |
| `rendezvous_phase_angle` | Yes | Yes | No | No | `src/maneuver.rs:406` |
| `universal_anomaly` | Yes | Yes | No | No | `src/propagate.rs:221` |
| `propagate` | Yes | Yes | No | No | `src/propagate.rs:316` |
| `propagate_j2_secular` | Yes | Yes | No | No | `src/propagate.rs:358` |
| `stumpff_c2` | Yes | Yes | No | No | `src/stumpff.rs:70` |
| `stumpff_c3` | Yes | Yes | No | No | `src/stumpff.rs:116` |
| `add` | Yes | Yes | No | No | `src/vector.rs:35` |
| `sub` | Yes | Yes | No | No | `src/vector.rs:66` |
| `scale` | Yes | Yes | No | No | `src/vector.rs:96` |
| `dot` | Yes | Yes | No | No | `src/vector.rs:127` |
| `cross` | Yes | Yes | No | No | `src/vector.rs:158` |
| `norm` | Yes | Yes | No | No | `src/vector.rs:191` |

Shared public items were also read: `State`, `Classical`, `Equinoctial`,
`Direction`, `Lambert`, `Hohmann`, `BiElliptic`, `J2Rates` and their fields in
`src/types.rs`; `classical::Delaunay` and its six fields;
`Error` and its three variants;
`Float`, its constants and methods; and `VERSION`. Units are given for dimensional
result fields, with radians inherited from module docs for angles. These plain
records do not enforce input ranges; function docs define validation. Classical
and equinoctial invariants and singularities are described. Direction and errors
have categorical invariants and no physical units. VERSION is metadata.
Float constants have value descriptions and method docs name libm and mathematical
operations, but do not systematically state domains, angle units, citations or
per-operation f32 evaluation. None of these shared items has local citation
provenance or a comprehensive f32 rule. Per-item runnable examples are also absent
for many fields/constants/methods: D6.1/D6.2 are not blanket passes.

Binding doc conventions: `docs/c-api.md` gives common units, each function's input
and result units, ABI field order, status kinds, optional detail and f32 types;
it delegates numerical domains to Rust/README and has no per-function citation or
intermediate precision rule. Its claim of 36 mathematical functions is stale
against 55 numerical/vector exports. `docs/wasm.md` states radians, consistent units,
f32 input narrowing/result widening, instance-local mutable transport, and panic
traps, but not intermediate precision or per-member citations/domains.
`docs/go.md` states units, typed errors and float32 transcendental evaluation in
float64 followed by rounding, and lists all pure-Go operations and cgo exclusions;
that shared statement is not repeated per function. `docs/python.md` lists all
55 functions and both precisions, units by C doc reference, error categories and
per-call details, but lacks local domains, citations and intermediate precision.
Generated Python function docstrings state the operation name, L/t/radians convention and OrbitError on C failure; they do not state domains, citations or intermediate precision.
These are documentation gaps, not authorization to change implementation/docs
outside this report.

D6.3: `src/error.rs` documents argument-order validation and the distinction
between InvalidInput, NoValue and NoConvergence. Structured function docs name
field validation; classical/equinoctial docs state circular/equatorial conventions,
radial and retrograde singularities and output wraps. Maneuver docs distinguish
signed Hohmann/bi-elliptic burns from magnitudes. `true_at_time` documents NoValue
but does not explicitly mention the propagated NoConvergence category of
`true_from_mean`. D6.4: README/spec citations use `read: none` / `locator: missing`
and make no claim to have read source texts; no new external source was consulted.
PLAN's later-work list still defers Python, more element sets and multirevolution
Lambert despite present ctypes, Delaunay and universal-variable multirevolution
APIs. Izzo/Gooding algorithms remain deferred. The original plan is unchanged.
D6.5 fails the strict per-function precision-documentation requirement above.

D6.2 examples are exercised by the gate's Rust doctests and checked C, Go, wasm
and Python examples. A successful example for a package does not supply an example
for every public item or every binding function. No such universal claim is made.

## Validation interpretation (D7)

D7.1/D7.2: `PROVENANCE.md`, PLAN C13/C14, fixture headers and
`wasm/examples/fixture_results.rs` were read. O/S/X references originate outside
the Rust core; the native R-row producer calls the core after reading fixture
inputs and validates error categories, then serializes core result bits. It is
appropriate for binding transport parity, not an independent validation route.
Binding tests do not satisfy D5.12's fresh-independent-point requirement: the
fresh SVERIF scalar oracle points are exercised only by core Rust tests. Historical
oracle version mismatches and unavailable upstream inventory remain as recorded
above. No fixture, generator, expected number, or tolerance was changed here.

D7.3: C and Python/wasm parity tests require exact bits for every transported
component, with no numerical tolerance. Go's shared replay helper uses the
fixture k, precision epsilon (2^-52 / 2^-23), and scale; a zero scale yields a zero
bound. Its X check uses k*eps*scale + abs(x-o), only where X is present.
The cgo agreement checks O for both implementations and allows 2*bound between
them; it does not run X. Some supplemental Go adapters intentionally compare
angles modulo a turn (longitude replay and true_at_time). Longitude replay additionally checks its principal range; the modulo comparison alone for true_at_time is not proof of that range.

D7.4/D7.5: the original fixture pair contains InvalidInput and NoValue but no
NoConvergence rows; the native transport producer accepts those same categories
for supplemental files. Thus a replay dispatcher recognizing a convergence code
is not evidence it occurred. Coverage gaps and non-replay spot tests are named in
the binding table. Independent route X, properties, all invalid-argument cases
and fresh wrap-edge properties for every function are not established by reading
binding replay tests; full D7.4 remains incomplete. No ignored test was introduced.
XLL f32 is excluded because its public surface is f64; Wine runtime availability
is reported independently of build success. Source/inventory checks here neither
read a task board nor modify a Petri net.

The delivery criteria are proved in `tests/sverif.rs`:
`binding_replay_audit_names_c_gaps_and_checks_python_inventory`,
`public_function_documentation_audit_is_complete`, and
`reported_kepler_panic_is_test_only`. Each failed against the pre-audit report;
results after the audit and the full gate are recorded below.

Focused validation: `nice -n 10 cargo test --offline --locked -j 2 --test sverif` passes all 11 tests, 0 ignored, in 0.02 s. `python3 -I tools/check_specs.py` passes: 18 specs, 49 functions, 49 implemented, all consistent. The gate also passes rustdoc section checks, rustfmt and Clippy with warnings as errors.

Ignored-test check: `cargo test --offline --locked -j 2 --test sverif -- --ignored` runs zero tests (11 filtered out), confirming no ignored SVERIF tests. Gate Go static analysis reports 0 issues.

Final gate rerun (2026-12-06): `nice -n 10 bash tools/gate.sh`, with
`TMPDIR=/tmp/skybuild-worker-demand-c096a0a423314508b0f9fe9aadf4d3fc/sverif-tmp`,
`XDG_RUNTIME_DIR=/tmp/skybuild-worker-demand-c096a0a423314508b0f9fe9aadf4d3fc/sverif-runtime`
and checkout-local `XDG_CACHE_HOME=target/sverif-cache`, exits 1 at the last runtime
stage. Rust default/no_std, 56 doctests, specs, fixtures, formatting/lints, C,
Go race tests and cross builds, wasm (11281 rows with equal bits), Python, Perl
(783 tests), Octave package (1/1) and replay (11281 rows, zero differences),
Excel (71 tests), and XLL cross build/lint all pass. An earlier run with TMPDIR
inside the checkout failed Octave package staging; external task-local staging
resolved that failure. Wine still reports:

```text
wineserver: mkdir /run/user/1000/wine/server-802-16805ac: Read-only file system
```

The private XDG_RUNTIME_DIR did not move Wine's server directory. No protected
runtime path, gate, source implementation, fixture or plan was changed to bypass
this check. XLL runtime requires a writable environment; no full-gate success is
claimed. The report and all three requested audit criteria are complete.
