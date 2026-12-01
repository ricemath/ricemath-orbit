# Convert state vectors to orbital elements (and back) in Rust

This page converts a Cartesian state vector (position, velocity) to classical Keplerian orbital
elements `p, e, i, raan, argp, nu` (RAAN, argument of periapsis, true anomaly) or to modified
equinoctial elements `p, f, g, h, k, l` (the set of Walker, Ireland and Owens), and back.
Lengths are in L, times in t, angles in rad.

## Compute classical and equinoctial elements from a state vector

Inputs: `r = [1, 0, 0]` L, `v = [0, 1.1, 0.1]` L/t, `mu = 1` L^3/t^2.

```rust
use ricemath_orbit::{Error, State, classical_to_equinoctial, classical_to_state};
use ricemath_orbit::{equinoctial_to_state, state_to_classical};
let state = State {
    r: [1.0_f64, 0.0, 0.0],
    v: [0.0, 1.1, 0.1],
};
let elements = state_to_classical(state, 1.0)?;
let equinoctial = classical_to_equinoctial(elements)?;
println!("{elements:?}");
println!("{equinoctial:?}");
let from_classical = classical_to_state(elements, 1.0)?;
let from_equinoctial = equinoctial_to_state(equinoctial, 1.0)?;
assert!((from_classical.v[1] - state.v[1]).abs() < 1e-12);
assert!((from_equinoctial.v[2] - state.v[2]).abs() < 1e-12);
Ok::<(), Error>(())
```

## Check inputs and ranges

| Input | Unit | Valid range | Outside the range |
|---|---|---|---|
| `r` | L | finite, not zero | `InvalidInput` `r` |
| `v` | L/t | finite | `InvalidInput` `v` |
| `mu` | L^3/t^2 | finite, `> 0` | `InvalidInput` `mu` |
| `p` (semi-latus rectum) | L | finite, `> 0` | `InvalidInput` `p` |
| `e` | dimensionless | finite, `>= 0` | `InvalidInput` `e` |
| `i` | rad | `[0, pi]` | `InvalidInput` `i` |
| `raan`, `argp`, `nu`, `l` | rad | finite | `InvalidInput` with the field name |
| `f`, `g`, `h`, `k` | dimensionless | finite | `InvalidInput` with the field name |

## Handle errors

Each function returns `Result<_, Error>`. `NoValue` means: radial motion (zero angular momentum);
`nu` or `l` with no point on the conic (at or beyond an asymptote); inclination pi in
`state_to_equinoctial`; or a result that is not finite.

## Check accuracy

Largest error in the [validation report](../validation-report.json), in units of `eps * scale`.

| Function | f64 | f32 | Row bound `k` |
|---|---|---|---|
| `classical_to_state` | 0.3490 | 0.3353 | 128 |
| `state_to_classical` | 0.8041 | 0.5270 | 128 |
| `equinoctial_to_state` | 0.5400 | 0.5370 | 128 |
| `state_to_equinoctial` | 0.7409 | 0.7931 | 128 |
| `classical_to_equinoctial` | 0.4167 | 0.2995 | 64 |
| `equinoctial_to_classical` | 0.4474 | 0.7283 | 64 |

These figures hold for the tested rows. They are not a global accuracy guarantee.

## Avoid pitfalls

- `p` is the semi-latus rectum, not the semi-major axis.
- Near circular or equatorial orbits, classical angles are ill-conditioned; use equinoctial elements.
- Circular orbits give `argp = 0`; equatorial orbits give `raan = 0`.
- Equinoctial elements are singular at `i = pi`. `f32::PI` lies above pi and is rejected as `i`.
- `classical_to_equinoctial` keeps the turns of the true longitude `l`.

## Related

`equinoctial_to_classical`, `propagate`, `j2_rates`.
Pages: [universal-variable propagation](propagate-orbit-with-universal-variables.md),
[Kepler and Barker equations](solve-kepler-and-barker-equations.md).
