# Worked examples

These examples show common orbit calculations with Rust and Python.

## Find position from elapsed time

A tracking team has an elliptical orbit with eccentricity 0.5. It measures a mean anomaly of 1 rad and needs the eccentric anomaly in radians.

```rust
use ricemath_orbit::kepler::eccentric_from_mean;
let eccentric_anomaly = eccentric_from_mean(1.0_f64, 0.5)?;
println!("E = {eccentric_anomaly} rad");
# Ok::<(), ricemath_orbit::Error>(())
```

```python
from pyrmathorbit import eccentric_from_mean

mean_anomaly = 1.0  # rad
eccentricity = 0.5
eccentric_anomaly = eccentric_from_mean(mean_anomaly, eccentricity)
print(f"E = {eccentric_anomaly} rad")
```

Printed result:

```text
E = 1.4987011335178484 rad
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
println!("r = {:?} km, v = {:?} km/s", end.r, end.v);
# Ok::<(), ricemath_orbit::Error>(())
```

```python
from math import pi
from pyrmathorbit import propagate

start = (1.0, 0.0, 0.0, 0.0, 1.0, 0.0)  # km, km/s
dt = pi / 2  # s
mu = 1.0  # km^3/s^2
end = propagate(start, dt, mu)
print(f"r = {end[:3]} km, v = {end[3:]} km/s")
```

Printed result:

```text
r = [0.0, 1.0, 0.0] km, v = [-1.0, 0.0, 0.0] km/s
```

The satellite reaches the next quarter of its circular path with the expected direction of motion.

## Raise an Earth orbit

A mission planner wants to move from a circular orbit at 6678 km to one at 42164 km. The calculation uses Earth's `mu = 398600.4418 km^3/s^2`.

```rust
use ricemath_orbit::maneuver::hohmann;
let transfer = hohmann(6678.0_f64, 42164.0, 398600.4418)?;
println!("dv1 = {} km/s, dv2 = {} km/s, tof = {} s", transfer.dv1, transfer.dv2, transfer.tof);
# Ok::<(), ricemath_orbit::Error>(())
```

```python
from pyrmathorbit import hohmann

transfer = hohmann(6678.0, 42164.0, 398600.4418)
print(f"dv1 = {transfer.dv1} km/s, dv2 = {transfer.dv2} km/s, tof = {transfer.tof} s")
```

Printed result:

```text
dv1 = 2.4257690283068585 km/s, dv2 = 1.4668387152844524 km/s, tof = 18990.051838481286 s
```

The two burns raise the orbit, and the transfer takes about 5.3 hours.
