# Expansion candidates after release 0.1

This is a proposed backlog, not a change to PLAN.md, the work packet, or release scope.
Evidence: AGENTS.md; PLAN.md scope, adjustments 1–5, C1–C14 and Later;
PROVENANCE.md; all 18 spec files; src/lib.rs public declarations; docs/sverif/dod.md.
Signatures below are sketches, not promised exports. Every generic T has bound Float.
No implementation, fixture, oracle, public export or dependency is changed here.

SKIPPED: upstream pinned documentation, adjacent module names/docstrings, and independent
licence verification. This session prohibits network access; no download was attempted.
No external source text was read. PROVENANCE.md permits documentation of mpmath 1.4.1,
numpy 2.5.5 and scipy 1.18.1, not their implementation sources. It lists Vallado
(as published), Izzo (2015), and Walker, Ireland and Owens (1985) without a readable local
copy. It mentions poliastro as MIT and archived, but supplies neither a pinned version
nor permission to read its code. No upstream function name or locator is inferred.
The candidates use repository-defined mathematics and identified user workflows;
upstream completeness cannot be claimed. Source/licence entries below are provenance
records, not a new licence grant. External research is explicitly gated where needed.

The existing extensions must not be proposed again: spec/delaunay.yaml and
spec/conic_point.yaml already cover Delaunay and point geometry; spec/lambert_multi.yaml
covers universal multi-revolution Lambert, though not the Izzo or Gooding methods.
The longitude, Lambert bounds, phasing, J2 periods and J2 mean-element propagation specs
also describe implemented extensions. PLAN.md's broad deferrals are historical scope
boundaries, not evidence that these functions are absent. Root exports alone omit extensions;
this plan uses spec signatures too and makes no implementation quality finding.

Source keys used in every table row:

- R: repository defining relations, MIT OR Apache-2.0 per PLAN.md; no upstream code port.
- V: Vallado, Fundamentals of Astrodynamics and Applications, “as published” per provenance;
  book, cite only, no text copied; read none, locator missing. Edition/licence detail unresolved.
- I: Izzo, Revisiting Lambert's problem (2015), “as published” per provenance;
  paper, cite only, no text copied; read none, locator missing. Reuse terms need verification.
- U: source not admitted or pinned in provenance; owner must approve a licence-checked row
  before research. No source is read and no implementation may start on this basis.

O means independent defining relations in mpmath at 60 digits; X means independent
numpy float64 or scipy brentq/solve_ivp; P means Rust properties. These routes never call
the implementation to obtain expected values. Future generator rows round f32 and f64
inputs separately, generate fixtures and manifest, and set C13 bounds before core rows.
All candidates require O, X and P, not just a property comparison to another core function.
O/X tooling uses the pinned BSD-3-Clause packages above; no new runtime dependency.
No reference values or external data are included here. A future ephemeris, gravity model,
Earth-orientation series or TLE dataset needs its own source terms and owner check.

Sizes are counts of medium rows, each with at most 40 minutes of model writing plus
separate test work. A simple Rust function with spec, independent oracle and generated
fixtures costs 1–2 rows (oracle preparation must be separately authorized before a
function row, since ordinary rows cannot edit tools or fixtures). Larger ranges below
split at the stated boundary rather than creating a single oversized medium row.
B = 6 additional medium rows per candidate: C 1, wasm 1, Go pure 1, Go cgo 1,
Python ctypes 1, pyo3 1. The done bar names both Go surfaces; no pyo3 surface is present,
so pyo3 also needs an owner-approved package/bootstrap row, shared across candidates.
These are lower-bound planning estimates; buffer/callback APIs need ABI design first.
Perl, MATLAB, Office.js and XLL extensions, if required by the future done bar, each need
separate scoped estimates; they are not silently included in B or declared complete.
No new tools, lint checkers or other crates are assumed for the five draft specs.

| Id / kind | Name and Rust signature sketch | User reason and its source | Source / licence | Oracle routes | Size (medium rows) | Needs and scope owner |
|---|---|---|---|---|---|---|
| C1 Convenience | `orbital_period<T: Float>(a: T, mu: T) -> Result<T, Error>` | Users with an elliptic semi-major axis need the period without assembling a state; frequent use derived from PLAN C2 and spec/maneuver.yaml flight time. | R; V textbook topic, unread | O Kepler period; X direct powers; P scaling and circular propagation | 1–2 + B | ASTRO-2; scaled arithmetic; decide positive underflow policy. Draft orbital_period.yaml. |
| C2 Convenience | `semi_major_axis_from_period<T: Float>(period: T, mu: T) -> Result<T, Error>` | Users selecting a repeat period need the inverse of C1; frequent use related to spec/phasing.yaml period selection. | R; V textbook topic, unread | O inverse Kepler law; X powers; P C1 inverse and unit scaling | 1–2 + B | ASTRO-2; scaled cube root; settle naming. Draft semi_major_axis_from_period.yaml. |
| C3 Convenience | `eccentricity_from_apsides<T: Float>(periapsis: T, apoapsis: T) -> Result<T, Error>` | Users specifying two apsis radii need e for Classical rather than deriving it; frequent use from spec/classical.yaml conic equation. | R; V textbook topic, unread | O apsis equations; X ratio; P reconstructed radius ratio and circle | 1–2 + B | ASTRO-2; elliptic only; decide rounded e=1 behavior. Draft eccentricity_from_apsides.yaml. |
| A6 Adjacent | `specific_energy<T: Float>(state: State<T>, mu: T) -> Result<T, Error>` | Propagation users need an invariant diagnostic directly from their state; frequent use explicitly required by PLAN route P and dod D4.5/D4.7. | R; V textbook topic, unread | O Cartesian Hamiltonian; X independent norm; P conservation and velocity reversal | 1–2 + B | ASTRO-2; cancellation and scaled arithmetic. Draft specific_energy.yaml. |
| C5 Convenience | `propagate_many<T: Float>(state: State<T>, times: &[T], mu: T, out: &mut [State<T>]) -> Result<(), Error>` | Users sampling an orbit need a caller-buffer batch form of propagate without writing the loop; frequent use implied by PLAN porkchop/buffer exclusion. | R; spec/propagate.yaml | O independent per-epoch states; X solve_ivp; P scalar parity and failure writes | 2 + B (buffer bindings may split) | ASTRO-2; define failure prefix and length validation before ABI work. Draft propagate_many.yaml. |
| S1 Sibling | `flight_path_to_state<T: Float>(r: T, speed: T, gamma: T, i: T, raan: T, u: T) -> Result<State<T>, Error>` | Users with local speed and flight-path angle need Cartesian initial conditions; PLAN adjustment 2 defers flight-path element sets. | R; V textbook topic, unread | O independent rotation; X matrix rotation; P norm/angle reconstruction | 2 + B | ASTRO-2; deferral partly superseded by conic_point, but inverse input form remains; choose u convention and radial limits. |
| S2 Sibling | `lambert_izzo<T: Float>(r1: [T; 3], r2: [T; 3], tof: T, mu: T, direction: Direction, revs: u32, right_branch: bool) -> Result<Lambert<T>, Error>` | Users wanting another Lambert method need independent conditioning/performance choices; PLAN adjustment 1 names Izzo. | I; paper terms unverified; no poliastro code | O independent time equation; X brentq; P endpoint propagation | 4–6 + B | ASTRO-2; paper admission already present but text unread; split derivation, root branches, reconstruction and tests. Original unread-paper reason still holds; multi-revolution availability alone is no longer a gap. |
| S3 Sibling | `lambert_gooding<T: Float>(r1: [T; 3], r2: [T; 3], tof: T, mu: T, direction: Direction, revs: u32, right_branch: bool) -> Result<Lambert<T>, Error>` | Users comparing transfer solvers need the other catalog method; PLAN adjustment 1 and Later name Gooding. | U; no Gooding source admitted; paper and terms must be selected | O independent time relation; X brentq; P endpoint propagation | 5–7 + B | ASTRO-2; source/algorithm research, root topology and branch mapping split into rows; original lack of researched method still holds. |
| S4 Sibling | `mean_to_osculating_j2<T: Float>(mean: Classical<T>, mu: T, j2: T, r_eq: T) -> Result<Classical<T>, Error>` | Users of secular J2 propagation need a defined map to instantaneous elements; PLAN Later explicitly defers mean/osculating conversion. | V; particular theory and source locator unresolved | O high-precision selected theory; X independent theory evaluation; P J2=0 and inverse when later provided | 4–6 + B | ASTRO-2; deferral still holds: propagate_j2_secular is not this map; select theory, order and singularity behavior before formulas. |
| A1 Adjacent | `propagate_cowell<T: Float, F: Fn(T, State<T>) -> Result<[T; 3], Error>>(state: State<T>, dt: T, mu: T, acceleration: F) -> Result<State<T>, Error>` | Users moving beyond secular rates need pluggable forces; PLAN adjustment 3 defers Cowell for an ODE integrator. | R/V topic; integrator source/terms not selected | O high-precision ODE; X solve_ivp; P zero-force Kepler and convergence | 6–8 + B; callback ABI extra | ASTRO-2 owns orbit forces; integrator belongs to ricemath-ode, catalog id unavailable here. Deferral still holds; do not add that dependency without owner approval; choose caller solver or separate adapter. |
| A2 Adjacent | `porkchop_grid<T: Float>(departures: &[State<T>], arrivals: &[State<T>], times: &[T], mu: T, out: &mut [T]) -> Result<(), Error>` | Transfer planners need a grid of costs; PLAN adjustment 3 names porkchop grids and their storage issue. | R; spec/lambert.yaml; no ephemeris data bundled | O independent Lambert cells; X brentq; P cell parity and grid layout | 3–4 + B (buffer ABI extra) | ASTRO-2; caller buffer removes allocation concern, but epoch layout, velocities, cost definition and per-cell failures still need design; no epoch/frame service in core. |
| A3 Adjacent | `tle_to_state<T: Float>(tle: &str, minutes_since_epoch: T) -> Result<State<T>, Error>` | Users with catalog two-line mean elements need states; PLAN adjustment 2 defers those elements. | U; TLE/SGP4 theory and test dataset terms unverified | O independent approved theory; X independent approved reference; P epoch/parse behavior | 8–12 + B; research first | Recommend separate catalog satellite-propagation crate, id unavailable, rather than ASTRO-2 two-body core; original model/element-set deferral still holds. TLE is not an osculating Classical value; no route is available yet. |
| A4 Adjacent | `rotate_state<T: Float>(state: State<T>, rotation: [[T; 3]; 3], rotation_rate: [[T; 3]; 3]) -> Result<State<T>, Error>` | Users comparing propagated states need consistent frames; frequent use from PLAN C2 Cartesian state workflow, not an asserted upstream API. | R; any real frame/time standard is U until admitted | O matrix products; X numpy matrices; P inverse rotation and moving-frame velocity | 2–3 + B | Recommend separate catalog frames/time crate, id unavailable; owner assigns it before work. Generic rotation needs no data; real frame transforms need time scales and separately licensed Earth-orientation data. |
| A5 Adjacent | `third_body_acceleration<T: Float>(r: [T; 3], body_r: [T; 3], body_mu: T) -> Result<[T; 3], Error>` | Users of a future Cowell adapter need differential third-body gravity; textbook topic within PLAN pluggable perturbations. | R/V topic; ephemerides excluded | O differential gravity; X independent vector formula; P origin cancellation and distant-body limit | 2 + B | ASTRO-2 force helper; research stable distant-body cancellation, collision errors and frame conventions; ephemeris owner must check data terms separately. |

The five drafts retain the existing spec fields, set status proposed and point to future
Rust tests and generator-owned fixture targets that do not exist yet. A proposed row id
is a label, not a created task or a modification to this task's fixed plan. Before dispatch,
the owner must authorize the oracle preparation paths and any shared export/binding rows;
ordinary function rows still obey their existing file restrictions. All future tests must
finish individually under one minute; no whole-board reads or Petri changes are needed.

Delivery checks (procedures for this docs-only row, not new runtime test files):
Given the document, when its candidate table is counted and fields inspected, then all
14 candidates have the seven required columns and the ranked list covers every id.
Given proposed/, when its YAML fields are inspected, then five specs match the existing
field set, each has O/X/P and status proposed, and each appears in the ranking.
Given the diff, when paths are inspected, then all product documents are under docs/sverif/;
the explicitly mandated docs/worker-notes/ session record is the sole exception to the
literal task criterion. No code, fixtures or existing plan is modified.
Given the completed documents, when the configured tools/gate.sh runs with local TMPDIR
and XDG_CACHE_HOME, then it must exit zero and end with GATE GREEN.

Validation outcome: document structure, YAML parsing and diff whitespace checks passed.
The exact requested gate invocation exits 1: checkout-local TMPDIR conflicts with
matlab/tests/test_pkg.m, whose build_pkg requires temporary output outside the checkout.
An unchanged-gate retry with dedicated external temporary storage passes that test and
all checks through Excel and XLL build/lint, then exits 1 at Wine: its server directory
is read-only. A writable XDG_RUNTIME_DIR did not resolve that environment restriction.
GATE GREEN was not reached; no protected code or gate file was changed to bypass it.

Ranked list, best use relative to size first; each line states the pre-start decision:

1. C1 orbital_period — approve orbital_period.yaml and the positive-underflow error policy.
2. C2 semi_major_axis_from_period — approve semi_major_axis_from_period.yaml and inverse API naming.
3. C3 eccentricity_from_apsides — approve eccentricity_from_apsides.yaml and reject rounded e=1.
4. A6 specific_energy — approve specific_energy.yaml and C13 cancellation bounds.
5. C5 propagate_many — approve propagate_many.yaml and prefix-write/length semantics across bindings.
6. S1 flight_path_to_state — fix argument conventions, gamma endpoints and radial-state behavior.
7. A5 third_body_acceleration — approve cancellation method and frame/collision contract.
8. A2 porkchop_grid — fix grid/time layout, cost definition, buffer lengths and cell-error representation.
9. S2 lambert_izzo — read admitted paper, verify terms, then specify roots and branch correspondence.
10. S3 lambert_gooding — admit a licence-checked source, then specify and budget the method.
11. A4 rotate_state — assign catalog ownership and fix rotation/rate convention; exclude real-frame data initially.
12. S4 mean_to_osculating_j2 — choose a cited theory, truncation order and element singularity policy.
13. A1 propagate_cowell — choose an owner-approved solver boundary and callback ABI without a new core dependency.
14. A3 tle_to_state — assign catalog ownership, admit theory/reference/data sources and approve validation routes.
