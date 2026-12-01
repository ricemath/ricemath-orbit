# ricemath-orbit

Two-body orbital mechanics in Rust for `f32` and `f64`: the anomaly conversions and the solutions of
Kepler's equation for the ellipse, the parabola and the hyperbola; propagation of a state by the universal
variable; conversions between a state and the classical or the modified equinoctial elements; the Lambert
problem (no full revolution, universal variables); Hohmann and bi-elliptic transfers and plane changes;
and the secular rates of the `J2` term with the sun-synchronous inclination. `no_std`, no allocation, no
unsafe code, results bit-identical on every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API (the `Float` trait, the error type, the state and element
structs, small vector helpers), the anomaly conversions and the Stumpff functions, the oracle fixtures of
every planned function and the gate. The SkyBuild factory writes the other functions row by row
(`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 60 digits and a second, independent mpmath route
(for the propagation: numerical integration of the two-body equations), against numpy or scipy in float64
(for the propagation: `scipy.integrate.solve_ivp`), and by properties (round trips, conservation of
energy and angular momentum, symmetries). Each tolerance is a small multiple of the rounding unit times
the condition scale of the row; the textbook forms fail it where their cancellation is larger than the
condition of the problem (a small Stumpff argument, the law of cosines of a small plane change, a nearly
equatorial inclination by `acos`; `PLAN.md` lists the cases). There is no comparison
with another astrodynamics package yet.

```rust
use ricemath_orbit::{mean_from_eccentric, true_from_eccentric};

let nu = true_from_eccentric(1.0_f64, 0.5).unwrap(); // 1.5155...
let m = mean_from_eccentric(1.0_f64, 0.5).unwrap(); // 0.5792...
```

The crate is unit-neutral: give all lengths in one unit `L` and all times in one unit `t`; the
gravitational parameter `mu` is then in `L^3 / t^2` and a speed in `L / t`. Angles are in radians.

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
