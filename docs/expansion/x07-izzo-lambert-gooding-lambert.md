# X07: Izzo Lambert and Gooding Lambert

Search of `src/` on 2026-12-15: `src/lambert.rs` has `lambert`, `lambert_multi` (universal variables,
multi-revolution), `lambert_min_energy`, `lambert_parabolic_time`. No Izzo or Gooding function existed.

| Function | Status |
| --- | --- |
| `lambert_izzo` | built |
| `lambert_izzo_multi` | built |
| Gooding Lambert (`lambert_gooding`) | left out |
| `lambert`, `lambert_multi` (universal variables) | already present |

## Built (module `ricemath_orbit::lambert_izzo`, `src/lambert_izzo.rs`)

```rust
pub fn lambert_izzo<T: Float>(r1: [T; 3], r2: [T; 3], tof: T, mu: T,
    direction: Direction) -> Result<Lambert<T>, Error>
pub fn lambert_izzo_multi<T: Float>(r1: [T; 3], r2: [T; 3], tof: T, mu: T,
    direction: Direction, revs: u32, right_branch: bool) -> Result<Lambert<T>, Error>
```

Units: positions `L`, `tof` `t`, `mu` `L^3/t^2`, velocities `L/t`. `revs` at most 65535. Errors:
`InvalidInput` (r1, r2, tof, mu, revs), `NoValue` (collinear, below the minimum time, non-finite).
Method: Izzo 2015 (Celest. Mech. Dyn. Astron. 121, 1-15), written from the mathematics; no text read.
The root is found by bisection, not Householder iteration. Accuracy falls near the parabolic transfer
(`x` near 1). `right_branch` true is the larger `x`, which is the low universal-variable branch, so
the flag is the opposite of `lambert_multi`. `lib.rs` has one added line, `pub mod lambert_izzo;`,
because a new module needs it.

## Tests

`tests/lambert_izzo.rs` replays `tests/data/lambert_izzo.tsv`. That file is written by
`tools/oracle/gen_lambert_izzo.py` from the rows of `gen_lambert_multi.py`: route O is mpmath at
60 digits, route X is the scipy `brentq` column. The bound is `|value - o| <= 128 * eps * scale`
with `eps = 2^-52`. The same test checks that the route X column stays within `1e-6` scale of
`o`. Property checks: agreement within 1e-8 with `lambert` / `lambert_multi` (those solvers are
replayed against their own mpmath fixtures), propagation reaches `r2` and `v2`, both branches
for N = 1..3, and ordered input errors. `spec/lambert_izzo.yaml` names the three routes.
`tools/check_specs.py` lists the module so the spec is part of the gate.
The C library (`capi/`) and the WebAssembly package (`wasm/`) export both functions;
`capi/tests/izzo.rs` and `wasm/tests/izzo.mjs` prove them. The Python package (`python/`, ctypes
and pyo3) has both functions; `python/tests/test_replay.py` replays their rows with identical bits.
Ada (`Ricemath_Orbit.Lambert_Izzo`, proved by `ada/tests/ricemath_orbit_izzo_tests.adb`: f64 replay of
the table, f32 property checks) and Perl (proved by the native-result replay `perl/t/10-replay.t`,
f64 and f32 bits) also have both functions.
The other language bindings and the 55-function audit in `docs/sverif/report.md` do not include
these functions, and their replay tests skip these rows. `tests/sverif.rs` keeps that audit on the closed set. A later task for
each language reads this file.

## Go (`go/`)

`go/lambert_izzo.go` has `NewLambertIzzo` and `LambertIzzoMulti`, the Go forms of `lambert_izzo` and
`lambert_izzo_multi`, with the same method and branch flag. `go/lambert_izzo_test.go` replays
`tests/data/lambert_izzo.tsv` (1080 rows, 72 error rows) under the same O and X bounds. `lambert_gooding` is
left out, so Go has no Gooding function.

## Left out

Gooding Lambert (Gooding 1990, Celest. Mech. Dyn. Astron. 48, 145-165): the method is not in
`PROVENANCE.md`, the paper is not available offline, and AGENTS.md forbids writing it from memory or from
other code. Later task: add the paper to `PROVENANCE.md`, then build `lambert_gooding`.
