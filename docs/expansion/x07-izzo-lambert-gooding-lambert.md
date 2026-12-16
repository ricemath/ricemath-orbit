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
(`x` near 1). `lib.rs` has one added line, `pub mod lambert_izzo;`, because a new module needs it.

## Tests

`tests/lambert_izzo.rs`: agreement within 1e-8 with `lambert`/`lambert_multi` (replayed against mpmath
fixtures in `tests/lambert.rs`, `tests/lambert_multi.rs`); propagation reaches `r2` and `v2`; both
branches for N=1..3; input errors. No new fixture was typed; a mpmath fixture for Izzo needs
`tools/oracle`, which a row may not edit.

## Left out

Gooding Lambert (Gooding 1990, Celest. Mech. Dyn. Astron. 48, 145-165): the method is not in
`PROVENANCE.md`, the paper is not available offline, and AGENTS.md forbids writing it from memory or from
other code. Later task: add the paper to `PROVENANCE.md`, then build `lambert_gooding`.
