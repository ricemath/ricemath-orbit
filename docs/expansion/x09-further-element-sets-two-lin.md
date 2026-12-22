# X09: further element sets (two-line-element mean elements)

## Update, task ORBIT-SGP4-RS (Rust only)

New signatures in `src/tle.rs` (module `ricemath_orbit::tle`, `f64` only, no allocation):

```rust
pub fn tle_checksum(line: &str) -> u8
pub fn parse_tle(line1: &str, line2: &str) -> Result<Tle, Error>
```

`Tle` holds the fields in the units of the file (degrees, rev/day, 1/earth radii). Source: Figure 11 and
Appendix B of AIAA 2006-6753 Rev 3, read directly (`docs/sources/aiaa-2006-6753-rev3.pdf`).

Left out, with the reason:

| Item | Reason |
|---|---|
| SGP4 propagator, near-earth and deep-space (position and velocity in TEME) | The paper (Rev 3) says that it does not repeat the equations (section I.B, "the complete equations ... are given in Hoots et al. (2004)") and its code listing is not in the PDF in a form read in this run. The equations and constants are in Spacetrack Report No. 3 (`docs/sources/spacetrack-report-3.pdf`, a scanned report). It was not read with certainty in the 30-turn limit of this run, and the citation rule forbids writing from memory. A later task must read the report (equations, constants set WGS-72 or the other set, deep-space terms) page by page, then write `src/sgp4.rs`, `spec/sgp4.yaml`, `tools/oracle/gen_sgp4.py` and the verification cases of the paper. |
| Constants set as a parameter | Part of the propagator. |

Status at the head of task ORBIT-X09-FURTHER-ELEMENT-SETS-TWO-LIN-RS: **nothing built in this run.**

C ABI (`capi/`) and wasm/TypeScript part of task ORBIT-X09-FURTHER-ELEMENT-SETS-TWO-LIN-C: **nothing built, so nothing exported.**

## Search of src/

A search of `src/` for `tle`, `two-line`, `two_line`, `spacetrack`, `brouwer`, `kozai`, `mean_element`
found no function. The modules present are `anomaly`, `classical`, `equinoctial`, `j2`, `kepler`,
`lambert`, `lambert_izzo`, `maneuver`, `propagate`, `stumpff`, `vector`, `types`, `float`, `error`.

## Functions named by the task

| Function | Status | Reason |
|---|---|---|
| Two-line-element mean elements to state (`tle_mean_to_state` or similar, SGP4-type) | left out | The source approved by the owner (Vallado et al. 2006, Revisiting Spacetrack Report #3, AIAA) is not on the machine of this run. The citation rule forbids a formula, equation number or locator that was not read, and the offline rule forbids inventing the data. Needs the paper text (see below). |
| State to two-line-element mean elements | left out | Same reason. |
| Other method variant (the task asks for both where two published methods differ) | left out | Cannot tell which methods the paper gives without reading it. |

## What was done

- `PROVENANCE.md`: a row for Vallado, Crawford, Hujsak and Kelso, *Revisiting Spacetrack Report #3*
  (AIAA, 2006), with `Read: none` and locator `missing`.
- This document.

No code, test, fixture or spec was added. Nothing in `src/`, `tests/`, `tools/` or `Cargo.toml` changed.

## What is needed to finish

The paper text (or a copy whose sha256 is known) placed under `docs/sources/` with its licence recorded
in `PROVENANCE.md`. With that, the functions can be written from the paper, with independent reference
values from mpmath (route S) and a read locator for each formula.

Also, the plan (`PLAN.md`, "Adjustments" item 2) lists two-line-element mean elements as a later
element set. That scope decision stands unless the owner says otherwise.

- Go (go/): nothing built for this part, so no Go port was written; the Rust functions it would mirror are not built either (see above).

Python part (ctypes and pyo3, task ORBIT-X09-FURTHER-ELEMENT-SETS-TWO-LIN-PY): nothing built, so no Python function is exported and no Python support was added.

MATLAB/Octave and Excel (Office.js, XLL) part of task ORBIT-X09-FURTHER-ELEMENT-SETS-TWO-LIN-MLXL: **nothing built, so nothing exported** (no function in `src/` or `capi/` to mirror; see the search above). Nothing added to `matlab/`, `excel/` or `excel-xll/`.
Ada and Perl part (ORBIT-X09-FURTHER-ELEMENT-SETS-TWO-LIN-ADAPL): nothing built, so no Ada port and no Perl binding was written for these functions.

## Source check, ORBIT-SGP4-PROPAGATOR-RS

Both reference PDFs are now present under `docs/sources/`; their hashes are recorded in
`PROVENANCE.md`. The parser in `src/tle.rs` exists. A propagator is still absent.

AIAA 2006-6753 Rev 3, section I.B (p. 4), says that the complete SGP4/SDP4 equations are
not repeated and refers to Hoots, Schumacher and Glover (2004), *History of Analytical
Orbit Modeling in the U. S. Space Surveillance System*, Journal of Guidance, Control,
and Dynamics 27(2), 174–185. Spacetrack Report No. 3, section 10 (p. 58), likewise omits
the deep-space perturbation equations and refers to Hujsak (1979) or Hujsak and Hoots
(1977); the following pages supply a FORTRAN listing.

The task requires a new implementation from equations, including deep-space resonance,
and forbids copying the paper's source code. The missing mathematical source must be
obtained before that implementation can be completed. No propagator, propagator spec,
or propagator reference data was added in this source-check run. The existing parser
and numerical implementation remain unchanged.
