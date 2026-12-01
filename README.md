# ricemath-orbit

Two-body orbital mechanics in Rust for `f32` and `f64`: the anomaly conversions and the solutions of
Kepler's equation for the ellipse, the parabola and the hyperbola; propagation of a state by the universal
variable; conversions between a state and the classical or the modified equinoctial elements; the Lambert
problem (no full revolution, universal variables); Hohmann and bi-elliptic transfers and plane changes;
and the secular rates of the `J2` term with the sun-synchronous inclination. `no_std`, no allocation, no
unsafe code, results bit-identical on every platform (all transcendental math through `libm`).

## Status: release 0.1 ready for the owner

Release 0.1.0 is implemented and validated. The owner publishes the first release. Nothing is on
crates.io yet; the crate keeps `publish = false`. See [the release checklist](docs/release-checklist-0.1.md).

Validation uses an mpmath oracle at 60 digits and a second, independent mpmath route
(for the propagation: numerical integration of the two-body equations), against numpy or scipy in float64
(for the propagation: `scipy.integrate.solve_ivp`), and by properties (round trips, conservation of
energy and angular momentum, symmetries). Each tolerance is a small multiple of the rounding unit times
the condition scale of the row; the textbook forms fail it where their cancellation is larger than the
condition of the problem (a small Stumpff argument, the law of cosines of a small plane change, a nearly
equatorial inclination by `acos`; `PLAN.md` lists the cases). There is no comparison
with another astrodynamics package yet. The validation report records route X coverage;
some functions have no route X rows.

```rust
use ricemath_orbit::{mean_from_eccentric, true_from_eccentric};

let nu = true_from_eccentric(1.0_f64, 0.5).unwrap(); // 1.5155...
let m = mean_from_eccentric(1.0_f64, 0.5).unwrap(); // 0.5792...
```

For a circular orbit with radius 1 and `mu = 1`, the period is `2 pi`. Propagate by a quarter period:

```rust
use ricemath_orbit::{propagate, State};

let initial = State {
    r: [1.0_f64, 0.0, 0.0],
    v: [0.0, 1.0, 0.0],
};
let next = propagate(initial, core::f64::consts::FRAC_PI_2, 1.0).unwrap();
for (got, expected) in next.r.into_iter().zip([0.0, 1.0, 0.0]) {
    assert!((got - expected).abs() < 1e-12);
}
for (got, expected) in next.v.into_iter().zip([-1.0, 0.0, 0.0]) {
    assert!((got - expected).abs() < 1e-12);
}
```

The crate is unit-neutral: give all lengths in one unit `L` and all times in one unit `t`; the
gravitational parameter `mu` is then in `L^3 / t^2` and a speed in `L / t`. Angles are in radians.

## Functions

The 28 orbital functions below are available at the crate root. Descriptions and short ranges follow
[`spec/`](spec/). All inputs must be finite; invalid domains and overflows return an error as specified.
The last two columns copy `worst` from [the validation report](docs/validation-report.json): maximum
route O error in units of `eps * scale` of each fixture row, **not** absolute error or units of its
acceptance bound `k * eps * scale`. These are measured fixture results, not global error guarantees.

| Function | What it gives | Stated range (short form) | f64 route O | f32 route O |
|---|---|---|---:|---:|
| `true_from_eccentric` | True anomaly from eccentric anomaly (ellipse) | Finite anomaly; 0 ≤ e < 1 | 4.489e-1 | 3.223e-1 |
| `eccentric_from_true` | Eccentric anomaly from true anomaly (ellipse) | Finite anomaly; 0 ≤ e < 1 | 4.387e-1 | 2.600e-1 |
| `mean_from_eccentric` | Mean anomaly from eccentric anomaly (ellipse) | Finite anomaly; 0 ≤ e < 1 | 6.013e-1 | 2.125e-1 |
| `true_from_hyperbolic` | True anomaly from hyperbolic anomaly | Finite anomaly; e > 1; no asymptote or overflow | 7.486e-1 | 4.637e-1 |
| `hyperbolic_from_true` | Hyperbolic anomaly from true anomaly | Finite anomaly; e > 1; no asymptote or overflow | 5.196e-1 | 3.998e-1 |
| `mean_from_hyperbolic` | Mean anomaly from hyperbolic anomaly | Finite anomaly; e > 1; no asymptote or overflow | 3.277e-1 | 4.652e-1 |
| `classical_to_state` | State from classical elements, every conic | p, mu > 0; e ≥ 0; 0 ≤ i ≤ pi; finite angles; within asymptote | 3.490e-1 | 3.353e-1 |
| `state_to_classical` | Classical elements from a state, every conic | mu > 0; nonradial state; raan, argp ∈ [0, 2 pi), nu ∈ (-pi, pi] | 8.041e-1 | 5.270e-1 |
| `equinoctial_to_state` | State from modified equinoctial elements | p, mu > 0; finite fields; w > 0; i ≠ pi | 5.400e-1 | 5.370e-1 |
| `state_to_equinoctial` | Modified equinoctial elements from a state | mu > 0; nonradial state; i ≠ pi; l ∈ [0, 2 pi) | 7.409e-1 | 7.931e-1 |
| `classical_to_equinoctial` | Modified equinoctial from classical elements | p > 0; e ≥ 0; 0 ≤ i < pi; finite angles | 4.167e-1 | 2.995e-1 |
| `equinoctial_to_classical` | Classical from modified equinoctial elements | p > 0; finite fields; w > 0; i ≠ pi | 4.474e-1 | 7.283e-1 |
| `j2_rates` | First-order J2 secular node, periapsis and mean-anomaly rates | a, mu, r_eq > 0; 0 ≤ e < 1; 0 ≤ i ≤ pi; finite j2 | 2.954e-1 | 1.702e-1 |
| `sun_synchronous_inclination` | Inclination for a specified sun-synchronous node rate | a, mu, r_eq > 0; 0 ≤ e < 1; finite rates; K ≠ 0; abs(raan_dot/K) ≤ 1 | 3.651e-1 | 4.032e-1 |
| `eccentric_from_mean` | Elliptic Kepler solution: eccentric anomaly | Finite M; 0 ≤ e < 1 | 5.345e-1 | 4.783e-1 |
| `hyperbolic_from_mean` | Hyperbolic Kepler solution: hyperbolic anomaly | Finite M; e > 1; no overflow | 4.489e-1 | 5.217e-1 |
| `true_from_parabolic_mean` | Barker solution: true anomaly from parabolic mean anomaly | Finite M; no overflow | 4.787e-1 | 4.123e-1 |
| `parabolic_mean_from_true` | Parabolic mean anomaly from true anomaly | Finite nu; abs(nu) < pi; no overflow | 3.463e-1 | 2.775e-1 |
| `true_from_mean` | True anomaly from mean anomaly, every conic | Finite M; e ≥ 0; no overflow | 3.202e-1 | 3.131e-1 |
| `lambert` | Endpoint velocities for a given transfer time; no full revolution | Finite nonzero r1, r2; tof, mu > 0; noncollinear; both directions | 3.586e0 | 2.420e0 |
| `hohmann` | Hohmann transfer between circular orbits | Finite radii, mu > 0 | 3.490e-1 | 7.423e-1 |
| `bielliptic` | Bi-elliptic transfer between circular orbits | Finite radii, mu > 0; rb ≥ max(r1, r2) | 6.408e-1 | 3.873e-1 |
| `plane_change` | Simple plane-change velocity increment | Finite speed ≥ 0; angle ∈ [0, pi] | 2.277e-1 | 1.377e-1 |
| `combined_plane_change` | Combined speed and plane-change velocity increment | Finite speeds ≥ 0; angle ∈ [0, pi] | 2.525e-1 | 2.161e-1 |
| `universal_anomaly` | Universal anomaly, every conic | Finite r0, mu > 0; finite rv0, alpha, dt; no overflow | 5.375e-1 | 4.199e-1 |
| `propagate` | Kepler propagation of a state, every conic | Finite state, dt; nonzero position; mu > 0; no overflow | 4.992e1 | 4.562e0 |
| `stumpff_c2` | Universal-variable Stumpff function c2 | Finite psi; no overflow (lower limit about -5.24e5 f64, -9.7e3 f32) | 1.702e0 | 2.199e0 |
| `stumpff_c3` | Universal-variable Stumpff function c3 | Finite psi; no result overflow | 1.852e0 | 1.791e0 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
