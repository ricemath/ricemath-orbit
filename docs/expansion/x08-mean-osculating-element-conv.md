# X08: mean/osculating element conversions (survey)

Task ORBIT-X08-MEAN-OSCULATING-ELEMENT-CONV-RS. This file lists each function named in the task text
and its status on the head of this branch. Later tasks for other languages read it.

## Search of src/

Search terms: `mean`, `osculat`, `elements`, `kepler` in `src/**/*.rs`. No function named `osculating`
or `mean_to_osculating` / `osculating_to_mean` exists in `src/`.

## Functions named in the task

| Function | Status | Reason / evidence |
|---|---|---|
| `mean_to_osculating` (J2 short-period terms, Brouwer-Lyddane family) | left out | Not in `src/`. `PLAN.md:50` lists "mean/osculating conversions" under "Later, not in 0.1". |
| `osculating_to_mean` (inverse of the above) | left out | Same as above. |

Related functions that already exist (not mean/osculating conversions, listed so that nothing is
rebuilt):

- `src/j2.rs:101` `j2_rates` (secular rates of the node, periapsis, mean anomaly).
- `src/j2.rs:215` `nodal_period`, `src/j2.rs:257` `apsidal_period`, `src/j2.rs:159` `sun_synchronous_inclination`.
- `src/kepler.rs:358` `true_from_mean` (Kepler solver, mean anomaly to true anomaly; not a mean/osculating conversion).
- `src/equinoctial.rs:385`, `:416`, `:470` mean/eccentric/true longitude conversions (also not mean/osculating).

## Why the two conversions are left out

1. `PLAN.md:50` puts mean/osculating conversions in the "Later, not in 0.1" list, so the omission is
   a recorded scope decision.
2. The conversion needs the first-order J2 short-period terms of a published theory (Brouwer 1959,
   Lyddane 1963 are the usual references). No such source is in `PROVENANCE.md`, and this run had no
   network access to read one. Writing the formulas from memory is forbidden by `AGENTS.md` section 1.3.
3. The fixture rule (`AGENTS.md` section 2) forbids typing reference values by hand. An independent
   reference for these conversions would need a numerical oracle (route S, mpmath) that is not in
   `tools/oracle/formulas.py`. Adding it changes `tools/`, which a function row may not touch.

## What would unblock the work

- Add a provenance row for a published J2 short-period theory (with its licence) to `PROVENANCE.md`.
- Add the mean/osculating definitions to `tools/oracle/formulas.py` so the fixture generator produces the
  reference rows.
- Then build `mean_to_osculating` and `osculating_to_mean` in a new `src/meanosc.rs` as one function row each.

## C and wasm/TypeScript status (ORBIT-X08-MEAN-OSCULATING-ELEMENT-CONV-C)

No mean/osculating conversion is built in `src/` on this head, so no C ABI (`capi/`) or wasm/TypeScript export is added for this part; nothing listed as built to expose.

## Python (ctypes and pyo3) status (ORBIT-X08-MEAN-OSCULATING-ELEMENT-CONV-PY)

No mean/osculating conversion is built in `src/` on this head, so no Python (ctypes or pyo3) binding is added for this part; nothing listed as built to expose.

## Go status (ORBIT-X08-MEAN-OSCULATING-ELEMENT-CONV-GO)

No mean/osculating conversion is built in `src/` on this head, so no Go port (`go/`) is added for this part; nothing listed as built to expose.

## Ada and Perl status (ORBIT-X08-MEAN-OSCULATING-ELEMENT-CONV-ADAPL)

No mean/osculating conversion is built in `src/` on this head, so no Ada or Perl binding is added for this part; nothing listed as built to expose.

## MATLAB/Octave and Excel status (ORBIT-X08-MEAN-OSCULATING-ELEMENT-CONV-MLXL)

No mean/osculating conversion is built in `src/` on this head, so no MATLAB/Octave, Office.js or XLL binding is added for this part; nothing listed as built to expose.
