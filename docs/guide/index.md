# Find an orbital calculation guide

Find Rust functions for two-body orbital motion: anomaly conversion, Kepler and Barker equations,
state propagation, orbital elements, Lambert transfers, maneuvers and first-order J2 precession.
Use one length unit L and time unit t throughout; angles are radians and `mu` is in L^3/t^2.

## What you can compute

The task groups follow the [README](../../README.md#what-you-can-compute).

- [Convert anomalies and solve Kepler and Barker equations](solve-kepler-and-barker-equations.md): find true anomaly from mean anomaly for elliptic, parabolic and hyperbolic orbits.
- [Compute Stumpff functions c2 and c3](compute-stumpff-functions.md): evaluate the dimensionless universal-variable functions, also called C(z) and S(z).
- [Propagate a Cartesian state with universal variables](propagate-orbit-with-universal-variables.md): advance position and velocity by a signed time step with Lagrange f and g functions.
- [Convert Cartesian states, classical and modified equinoctial elements](convert-orbital-elements.md): convert position and velocity to Keplerian or Walker–Ireland–Owens elements and back.
- [Solve a Lambert transfer with universal variables](solve-lambert-transfer.md): find endpoint velocities from two positions and a time of flight without a full revolution.
- [Compute Hohmann, bi-elliptic transfers and plane changes](compute-orbit-transfer-maneuvers.md): compute signed circular-orbit burns, transfer times and plane-change delta-v magnitudes.
- [Compute J2 secular rates and sun-synchronous inclination](compute-j2-rates-and-sun-synchronous-inclination.md): calculate nodal and apsidal precession or an inclination for a supplied node rate.
- [Use numbers with an uncertainty](numbers-with-an-uncertainty.md): a later, optional page on measured inputs and results with a `std_dev`; the plain calls above do not change.

## Which function do I need?

| Question or search term | Public function | Guide |
|---|---|---|
| I know mean anomaly; what is true anomaly? Kepler equation, Barker equation, ellipse, parabola, hyperbola | `true_from_mean`; `eccentric_from_mean`, `hyperbolic_from_mean` for E or H | [Solve Kepler and Barker equations](solve-kepler-and-barker-equations.md) |
| Convert eccentric, hyperbolic or true anomaly to mean anomaly (or back) | `mean_from_eccentric`, `mean_from_hyperbolic`, `parabolic_mean_from_true`; the `true_from_*` maps | [Convert anomalies](solve-kepler-and-barker-equations.md) |
| Evaluate C(z), S(z), c2, c3 or Stumpff functions | `stumpff_c2`, `stumpff_c3` | [Compute Stumpff functions](compute-stumpff-functions.md) |
| Where will my state vector be after dt? Kepler propagation, universal anomaly, f and g | `propagate`, `universal_anomaly` | [Propagate an orbit](propagate-orbit-with-universal-variables.md) |
| Convert position and velocity to orbital elements; Keplerian or modified equinoctial elements | `state_to_classical`, `state_to_equinoctial`; `classical_to_state`, `equinoctial_to_state` for the reverse | [Convert orbital elements](convert-orbital-elements.md) |
| Convert between classical and equinoctial element sets | `classical_to_equinoctial`, `equinoctial_to_classical` | [Convert element sets](convert-orbital-elements.md) |
| Which velocities connect two positions in a given time of flight? Lambert boundary-value problem | `lambert` | [Solve a Lambert transfer](solve-lambert-transfer.md) |
| How much delta-v and time to raise or lower a circular orbit? Hohmann or bi-elliptic transfer | `hohmann`, `bielliptic` | [Compute transfer maneuvers](compute-orbit-transfer-maneuvers.md) |
| How much delta-v to change inclination or plane, with or without a speed change? | `plane_change`, `combined_plane_change` | [Compute plane changes](compute-orbit-transfer-maneuvers.md) |
| What are J2 nodal regression, RAAN drift, apsidal precession and mean-anomaly rate? | `j2_rates` | [Compute J2 rates](compute-j2-rates-and-sun-synchronous-inclination.md) |
| What inclination gives my desired node rate? Sun-synchronous orbit | `sun_synchronous_inclination` | [Solve for inclination](compute-j2-rates-and-sun-synchronous-inclination.md) |

## Check units, errors and validation

Each task page lists inputs, ranges, errors, tested accuracy and pitfalls.
See the [README function and units table](../../README.md#find-a-function-and-its-units),
[specifications](../../spec/), [validation report](../validation-report.json),
and [validation routes](../../PLAN.md#sources-and-validation-routes).
All README task groups have pages.
