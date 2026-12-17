# X09: further element sets (two-line-element mean elements)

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
