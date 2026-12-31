# Worked examples

These examples show common orbit calculations with Rust and Python.

## Find position from elapsed time

A tracking team has an elliptical orbit with eccentricity 0.5. It measures a mean anomaly of 1 rad and needs the eccentric anomaly in radians.

```rust
use ricemath_orbit::kepler::eccentric_from_mean;
let eccentric_anomaly = eccentric_from_mean(1.0_f64, 0.5)?;
println!("E = {eccentric_anomaly:.6} rad");
# Ok::<(), ricemath_orbit::Error>(())
```

```python
from pyrmathorbit import eccentric_from_mean

mean_anomaly = 1.0  # rad
eccentricity = 0.5
eccentric_anomaly = eccentric_from_mean(mean_anomaly, eccentricity)
print(f"E = {eccentric_anomaly:.6f} rad")
```

Printed result:

```text
E = 1.498701 rad
```

The result gives the satellite's position along its ellipse as an angle from periapsis.

## Move a circular orbit forward

A satellite is at radius 1 km with speed 1 km/s around a body with `mu = 1 km^3/s^2`. After `pi/2` seconds, its position and velocity should turn by a quarter orbit.

```rust
use ricemath_orbit::{State, propagate};
let start = State {
    r: [1.0_f64, 0.0, 0.0],
    v: [0.0, 1.0, 0.0],
};
let end = propagate(start, core::f64::consts::FRAC_PI_2, 1.0)?;
println!("r = [{:.6}, {:.6}, {:.6}] km, v = [{:.6}, {:.6}, {:.6}] km/s", end.r[0], end.r[1], end.r[2], end.v[0], end.v[1], end.v[2]);
# Ok::<(), ricemath_orbit::Error>(())
```

```python
from math import pi
from pyrmathorbit import propagate

start = (1.0, 0.0, 0.0, 0.0, 1.0, 0.0)  # km, km/s
dt = pi / 2  # s
mu = 1.0  # km^3/s^2
end = propagate(start, dt, mu)
print(f"r = [{end[0]:.6f}, {end[1]:.6f}, {end[2]:.6f}] km, v = [{end[3]:.6f}, {end[4]:.6f}, {end[5]:.6f}] km/s")
```

Printed result:

```text
r = [0.000000, 1.000000, 0.000000] km, v = [-1.000000, 0.000000, 0.000000] km/s
```

The satellite reaches the next quarter of its circular path with the expected direction of motion.

## Raise an Earth orbit

A mission planner wants to move from a circular orbit at 6678 km to one at 42164 km. The calculation uses Earth's `mu = 398_600.441_8 km^3/s^2`.

```rust
use ricemath_orbit::maneuver::hohmann;
let transfer = hohmann(6678.0_f64, 42164.0, 398_600.441_8)?;
println!("dv1 = {:.6} km/s, dv2 = {:.6} km/s, tof = {:.6} s", transfer.dv1, transfer.dv2, transfer.tof);
# Ok::<(), ricemath_orbit::Error>(())
```

```python
from pyrmathorbit import hohmann

transfer = hohmann(6678.0, 42164.0, 398_600.441_8)
print(f"dv1 = {transfer.dv1:.6f} km/s, dv2 = {transfer.dv2:.6f} km/s, tof = {transfer.tof:.6f} s")
```

Printed result:

```text
dv1 = 2.425769 km/s, dv2 = 1.466839 km/s, tof = 18990.051838 s
```

The two burns raise the orbit, and the transfer takes about 5.3 hours.
