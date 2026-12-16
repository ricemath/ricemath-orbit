# X09: further element sets (two-line-element mean elements)

Date: 2026-12-16. Task ORBIT-X09-FURTHER-ELEMENT-SETS-TWO-LIN-RS. Owner request 2026-12-15.

## Search result (step 1)

Names searched in `src/` and in `spec/`, `docs/`: flight-path angle, Delaunay, two-line element (TLE),
mean elements (Brouwer, Kozai, Hoots), SGP4.

| Function or set | State | Evidence |
|---|---|---|
| Flight-path angle | already present | `src/classical.rs:437` `pub fn flight_path_angle<T: Float>(e: T, nu: T) -> Result<T, Error>` |
| Delaunay set: `classical_to_delaunay` | already present | `src/classical.rs:285` (listed in `docs/sverif/report.md`) |
| Delaunay set: `delaunay_to_classical` | already present | `src/classical.rs:352` (listed in `docs/sverif/report.md`) |
| Two-line-element mean elements (TLE) | left out (see below) | no function in `src/`; no text match for "two-line", "TLE", "Brouwer", "Kozai", "Hoots" or "SGP4" |

## Built in this task

Nothing. Step 2 needs a published method for the two-line-element mean elements, and none is available
to this run:

- `PROVENANCE.md` has no row for a TLE or SGP4 source. AGENTS.md section 1.1 requires a licence check and
  a new row before any source is read. The owner has not approved one.
- The run is offline. No text of the method (Hoots and Roehrich 1980, or Vallado et al. 2006) was read,
  and no reference values were obtained. Writing the formulas from memory is not allowed (AGENTS.md
  section 1.3), and inventing reference values is not allowed.
- AGENTS.md section 5 item 2 and `PLAN.md` line 39 record the two-line-element mean elements as "later".
  The owner's 2026-12-15 request overrides that for this task, but the source step above is still open.
- The task depends on ORBIT-X08-MEAN-OSCULATING-ELEMENT-CONV-RS, which is `in-progress` and not merged.

## Functions to add (not built)

None were built. If the owner approves a source, the function set is for a later row:

- `tle_mean_elements` (name not fixed; the method must be named by the source: Hoots-Roehrich SGP4 mean
  elements, or the Brouwer-Kozai set). Units: angles in radians, semi-major axis in the crate length unit.
  Valid range: eccentricity 0 <= e < 1. Citation: to be chosen with the source.

## Next step for the owner

1. Approve a source row in `PROVENANCE.md` (for example Vallado et al. 2006, "Revisiting Spacetrack Report
   #3", an AIAA paper), and say whether to read it for the formulas.
2. Merge ORBIT-X08 first, so the mean/osculating conversions are available to the TLE functions.

Gate: `tools/gate.sh` is unchanged in this task (no code was changed).
