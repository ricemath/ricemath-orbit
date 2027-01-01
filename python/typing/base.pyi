from collections.abc import Sequence
from dataclasses import dataclass
from enum import IntEnum
from typing import Protocol, overload

from pyrmathorbit._errors import OrbitError as OrbitError
from pyrmathorbit._functions import __all__ as __all__

__version__: str
BACKEND: str

class Measured(Protocol):
    @property
    def nominal(self) -> float: ...
    @property
    def std_dev(self) -> float: ...

class NearLimitWarning(UserWarning): ...

class MeasuredTuple(Sequence[object]):
    unavailable: dict[str, str]

@dataclass(frozen=True)
class Hohmann:
    dv1: float
    dv2: float
    tof: float

@dataclass(frozen=True)
class BiElliptic:
    dv1: float
    dv2: float
    dv3: float
    tof: float

@dataclass(frozen=True)
class J2Rates:
    raan_dot: float
    argp_dot: float
    mean_anomaly_dot: float

class Direction(IntEnum):
    PROGRADE = 0
    RETROGRADE = 1

class LibraryNotFoundError(OSError): ...
class InvalidInputError(OrbitError, ValueError): ...
class NoValueError(OrbitError, ArithmeticError): ...
class NoConvergenceError(OrbitError, ArithmeticError): ...
class NullPointerError(OrbitError, ValueError): ...
class PanicError(OrbitError, ArithmeticError): ...
class UnknownError(OrbitError, ArithmeticError): ...

@overload
def true_from_eccentric(eccentric_anomaly: float, e: float) -> float: ...
@overload
def true_from_eccentric(
    eccentric_anomaly: Measured | float, e: Measured | float
) -> float | Measured: ...
@overload
def eccentric_from_true(true_anomaly: float, e: float) -> float: ...
@overload
def eccentric_from_true(
    true_anomaly: Measured | float, e: Measured | float
) -> float | Measured: ...
@overload
def mean_from_eccentric(eccentric_anomaly: float, e: float) -> float: ...
@overload
def mean_from_eccentric(
    eccentric_anomaly: Measured | float, e: Measured | float
) -> float | Measured: ...
@overload
def true_from_hyperbolic(hyperbolic_anomaly: float, e: float) -> float: ...
@overload
def true_from_hyperbolic(
    hyperbolic_anomaly: Measured | float, e: Measured | float
) -> float | Measured: ...
@overload
def hyperbolic_from_true(true_anomaly: float, e: float) -> float: ...
@overload
def hyperbolic_from_true(
    true_anomaly: Measured | float, e: Measured | float
) -> float | Measured: ...
@overload
def mean_from_hyperbolic(hyperbolic_anomaly: float, e: float) -> float: ...
@overload
def mean_from_hyperbolic(
    hyperbolic_anomaly: Measured | float, e: Measured | float
) -> float | Measured: ...
@overload
def eccentric_from_mean(mean_anomaly: float, e: float) -> float: ...
@overload
def eccentric_from_mean(
    mean_anomaly: Measured | float, e: Measured | float
) -> float | Measured: ...
@overload
def hyperbolic_from_mean(mean_anomaly: float, e: float) -> float: ...
@overload
def hyperbolic_from_mean(
    mean_anomaly: Measured | float, e: Measured | float
) -> float | Measured: ...
@overload
def true_from_parabolic_mean(mean_anomaly: float) -> float: ...
@overload
def true_from_parabolic_mean(mean_anomaly: Measured | float) -> float | Measured: ...
@overload
def parabolic_mean_from_true(true_anomaly: float) -> float: ...
@overload
def parabolic_mean_from_true(true_anomaly: Measured | float) -> float | Measured: ...
@overload
def true_from_mean(mean_anomaly: float, e: float) -> float: ...
@overload
def true_from_mean(mean_anomaly: Measured | float, e: Measured | float) -> float | Measured: ...
@overload
def stumpff_c2(psi: float) -> float: ...
@overload
def stumpff_c2(psi: Measured | float) -> float | Measured: ...
@overload
def stumpff_c3(psi: float) -> float: ...
@overload
def stumpff_c3(psi: Measured | float) -> float | Measured: ...
@overload
def j2_rates(a: float, e: float, i: float, mu: float, j2: float, r_eq: float) -> J2Rates: ...
@overload
def j2_rates(
    a: Measured | float,
    e: Measured | float,
    i: Measured | float,
    mu: Measured | float,
    j2: Measured | float,
    r_eq: Measured | float,
) -> J2Rates: ...
@overload
def hohmann(r1: float, r2: float, mu: float) -> Hohmann: ...
@overload
def hohmann(r1: Measured | float, r2: Measured | float, mu: Measured | float) -> Hohmann: ...
@overload
def bielliptic(r1: float, rb: float, r2: float, mu: float) -> BiElliptic: ...
@overload
def bielliptic(
    r1: Measured | float, rb: Measured | float, r2: Measured | float, mu: Measured | float
) -> BiElliptic: ...
@overload
def plane_change(v: float, angle: float) -> float: ...
@overload
def plane_change(v: Measured | float, angle: Measured | float) -> float | Measured: ...
@overload
def combined_plane_change(v1: float, v2: float, angle: float) -> float: ...
@overload
def combined_plane_change(
    v1: Measured | float, v2: Measured | float, angle: Measured | float
) -> float | Measured: ...
@overload
def sun_synchronous_inclination(
    a: float, e: float, raan_dot: float, mu: float, j2: float, r_eq: float
) -> float: ...
@overload
def sun_synchronous_inclination(
    a: Measured | float,
    e: Measured | float,
    raan_dot: Measured | float,
    mu: Measured | float,
    j2: Measured | float,
    r_eq: Measured | float,
) -> float | Measured: ...
@overload
def nodal_period(a: float, e: float, i: float, mu: float, j2: float, r_eq: float) -> float: ...
@overload
def nodal_period(
    a: Measured | float,
    e: Measured | float,
    i: Measured | float,
    mu: Measured | float,
    j2: Measured | float,
    r_eq: Measured | float,
) -> float | Measured: ...
@overload
def apsidal_period(a: float, e: float, i: float, mu: float, j2: float, r_eq: float) -> float: ...
@overload
def apsidal_period(
    a: Measured | float,
    e: Measured | float,
    i: Measured | float,
    mu: Measured | float,
    j2: Measured | float,
    r_eq: Measured | float,
) -> float | Measured: ...
@overload
def sun_synchronous_semi_major_axis(
    e: float, i: float, raan_dot: float, mu: float, j2: float, r_eq: float
) -> float: ...
@overload
def sun_synchronous_semi_major_axis(
    e: Measured | float,
    i: Measured | float,
    raan_dot: Measured | float,
    mu: Measured | float,
    j2: Measured | float,
    r_eq: Measured | float,
) -> float | Measured: ...
@overload
def time_of_flight(p: float, e: float, nu1: float, nu2: float, mu: float) -> float: ...
@overload
def time_of_flight(
    p: Measured | float,
    e: Measured | float,
    nu1: Measured | float,
    nu2: Measured | float,
    mu: Measured | float,
) -> float | Measured: ...
@overload
def true_at_time(p: float, e: float, nu0: float, dt: float, mu: float) -> float: ...
@overload
def true_at_time(
    p: Measured | float,
    e: Measured | float,
    nu0: Measured | float,
    dt: Measured | float,
    mu: Measured | float,
) -> float | Measured: ...
@overload
def departure_delta_v(r: float, v_inf: float, mu: float) -> float: ...
@overload
def departure_delta_v(
    r: Measured | float, v_inf: Measured | float, mu: Measured | float
) -> float | Measured: ...
@overload
def rendezvous_phase_angle(r1: float, r2: float, mu: float) -> float: ...
@overload
def rendezvous_phase_angle(
    r1: Measured | float, r2: Measured | float, mu: Measured | float
) -> float | Measured: ...
@overload
def phasing(r: float, phase: float, revs: int, mu: float) -> Hohmann: ...
@overload
def phasing(
    r: Measured | float, phase: Measured | float, revs: int, mu: Measured | float
) -> Hohmann: ...

# Part 2: vectors are three numbers; elements and states are flat sequences in C field order
# (state: r then v). Structured results are flat tuples of floats in the same order.
def add(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]: ...
def sub(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]: ...
def scale(s: float, a: Sequence[float]) -> tuple[float, ...]: ...
def dot(a: Sequence[float], b: Sequence[float]) -> float: ...
def cross(a: Sequence[float], b: Sequence[float]) -> tuple[float, ...]: ...
def norm(a: Sequence[float]) -> float: ...
@overload
def classical_to_state(elements: Sequence[float], mu: float) -> tuple[float, ...]: ...
@overload
def classical_to_state(
    elements: Sequence[float], mu: Measured | float
) -> tuple[float, ...] | MeasuredTuple: ...
def state_to_classical(state: Sequence[float], mu: float) -> tuple[float, ...]: ...
@overload
def classical_to_delaunay(elements: Sequence[float], mu: float) -> tuple[float, ...]: ...
@overload
def classical_to_delaunay(
    elements: Sequence[float], mu: Measured | float
) -> tuple[float, ...] | MeasuredTuple: ...
@overload
def delaunay_to_classical(d: Sequence[float], mu: float) -> tuple[float, ...]: ...
@overload
def delaunay_to_classical(
    d: Sequence[float], mu: Measured | float
) -> tuple[float, ...] | MeasuredTuple: ...
@overload
def flight_path_angle(e: float, nu: float) -> float: ...
@overload
def flight_path_angle(e: Measured | float, nu: Measured | float) -> float | Measured: ...
@overload
def radius_at_true(p: float, e: float, nu: float) -> float: ...
@overload
def radius_at_true(
    p: Measured | float, e: Measured | float, nu: Measured | float
) -> float | Measured: ...
@overload
def speed_at_true(p: float, e: float, nu: float, mu: float) -> float: ...
@overload
def speed_at_true(
    p: Measured | float, e: Measured | float, nu: Measured | float, mu: Measured | float
) -> float | Measured: ...
@overload
def true_at_radius(p: float, e: float, r: float) -> float: ...
@overload
def true_at_radius(
    p: Measured | float, e: Measured | float, r: Measured | float
) -> float | Measured: ...
@overload
def equinoctial_to_state(elements: Sequence[float], mu: float) -> tuple[float, ...]: ...
@overload
def equinoctial_to_state(
    elements: Sequence[float], mu: Measured | float
) -> tuple[float, ...] | MeasuredTuple: ...
def state_to_equinoctial(state: Sequence[float], mu: float) -> tuple[float, ...]: ...
def classical_to_equinoctial(elements: Sequence[float]) -> tuple[float, ...]: ...
def equinoctial_to_classical(elements: Sequence[float]) -> tuple[float, ...]: ...
@overload
def mean_longitude_from_true(f: float, g: float, true_longitude: float) -> float: ...
@overload
def mean_longitude_from_true(
    f: Measured | float, g: Measured | float, true_longitude: Measured | float
) -> float | Measured: ...
@overload
def eccentric_longitude_from_mean(f: float, g: float, mean_longitude: float) -> float: ...
@overload
def eccentric_longitude_from_mean(
    f: Measured | float, g: Measured | float, mean_longitude: Measured | float
) -> float | Measured: ...
@overload
def true_longitude_from_mean(f: float, g: float, mean_longitude: float) -> float: ...
@overload
def true_longitude_from_mean(
    f: Measured | float, g: Measured | float, mean_longitude: Measured | float
) -> float | Measured: ...
def lambert(
    r1: Sequence[float], r2: Sequence[float], tof: float, mu: float, direction: int
) -> tuple[float, ...]: ...
def lambert_multi(
    r1: Sequence[float],
    r2: Sequence[float],
    tof: float,
    mu: float,
    direction: int,
    revs: int,
    right_branch: int,
) -> tuple[float, ...]: ...
def lambert_min_energy(
    r1: Sequence[float], r2: Sequence[float], mu: float, direction: int
) -> tuple[float, ...]: ...
def lambert_parabolic_time(
    r1: Sequence[float], r2: Sequence[float], mu: float, direction: int
) -> float: ...
def lambert_izzo(
    r1: Sequence[float], r2: Sequence[float], tof: float, mu: float, direction: int
) -> tuple[float, ...]: ...
def lambert_izzo_multi(
    r1: Sequence[float],
    r2: Sequence[float],
    tof: float,
    mu: float,
    direction: int,
    revs: int,
    right_branch: int,
) -> tuple[float, ...]: ...
@overload
def universal_anomaly(r0: float, rv0: float, alpha: float, dt: float, mu: float) -> float: ...
@overload
def universal_anomaly(
    r0: Measured | float,
    rv0: Measured | float,
    alpha: Measured | float,
    dt: Measured | float,
    mu: Measured | float,
) -> float | Measured: ...
def propagate(state: Sequence[float], dt: float, mu: float) -> tuple[float, ...]: ...
def cw_state_transition(n: float, t: float) -> tuple[float, ...]: ...
def cw_propagate(state: Sequence[float], n: float, t: float) -> tuple[float, ...]: ...
def cw_two_impulse(state: Sequence[float], n: float, tof: float) -> tuple[float, ...]: ...
def hill_drift_per_orbit(da: float) -> float: ...
def hill_drift_rate(n: float, da: float) -> float: ...
def edelbaum_delta_v(v0: float, vf: float, di: float) -> float: ...
def edelbaum_start_yaw(v0: float, vf: float, di: float) -> float: ...
def constant_acceleration_time(dv: float, a: float) -> float: ...
def oberth_excess_speed(v_inf: float, dv: float, rp: float, mu: float) -> float: ...
def ground_track_shift(period: float, omega: float) -> float: ...
def repeat_ground_track_semi_major_axis(revs: int, days: int, omega: float, mu: float) -> float: ...
def cr3bp_mass_ratio(m1: float, m2: float) -> float: ...
def cr3bp_acceleration(r: Sequence[float], v: Sequence[float], m: float) -> tuple[float, ...]: ...
def jacobi_constant(r: Sequence[float], v: Sequence[float], m: float) -> float: ...
def lagrange_points(m: float) -> tuple[float, ...]: ...
def cr3bp_angular_rate(mu_total: float, a: float) -> float: ...
def cr3bp_to_si(state: Sequence[float], a: float, n: float) -> tuple[float, ...]: ...
def cr3bp_from_si(state: Sequence[float], a: float, n: float) -> tuple[float, ...]: ...
def cr3bp_time_to_si(t: float, n: float) -> float: ...
def cr3bp_time_from_si(t: float, n: float) -> float: ...
def state_transition_matrix(state: Sequence[float], dt: float, mu: float) -> tuple[float, ...]: ...
def propagate_covariance(
    state: Sequence[float], cov: Sequence[float], dt: float, mu: float
) -> tuple[float, ...]: ...
def propagate_covariance_with_noise(
    state: Sequence[float], cov: Sequence[float], noise: Sequence[float], dt: float, mu: float
) -> tuple[float, ...]: ...
@overload
def propagate_j2_secular(
    elements: Sequence[float], dt: float, mu: float, j2: float, r_eq: float
) -> tuple[float, ...]: ...
@overload
def propagate_j2_secular(
    elements: Sequence[float],
    dt: Measured | float,
    mu: Measured | float,
    j2: Measured | float,
    r_eq: Measured | float,
) -> tuple[float, ...] | MeasuredTuple: ...

true_from_eccentric_f32 = true_from_eccentric
eccentric_from_true_f32 = eccentric_from_true
mean_from_eccentric_f32 = mean_from_eccentric
true_from_hyperbolic_f32 = true_from_hyperbolic
hyperbolic_from_true_f32 = hyperbolic_from_true
mean_from_hyperbolic_f32 = mean_from_hyperbolic
eccentric_from_mean_f32 = eccentric_from_mean
hyperbolic_from_mean_f32 = hyperbolic_from_mean
true_from_parabolic_mean_f32 = true_from_parabolic_mean
parabolic_mean_from_true_f32 = parabolic_mean_from_true
true_from_mean_f32 = true_from_mean
stumpff_c2_f32 = stumpff_c2
stumpff_c3_f32 = stumpff_c3
j2_rates_f32 = j2_rates
hohmann_f32 = hohmann
bielliptic_f32 = bielliptic
plane_change_f32 = plane_change
combined_plane_change_f32 = combined_plane_change
sun_synchronous_inclination_f32 = sun_synchronous_inclination
nodal_period_f32 = nodal_period
apsidal_period_f32 = apsidal_period
sun_synchronous_semi_major_axis_f32 = sun_synchronous_semi_major_axis
time_of_flight_f32 = time_of_flight
true_at_time_f32 = true_at_time
departure_delta_v_f32 = departure_delta_v
rendezvous_phase_angle_f32 = rendezvous_phase_angle
phasing_f32 = phasing
add_f32 = add
sub_f32 = sub
scale_f32 = scale
dot_f32 = dot
cross_f32 = cross
norm_f32 = norm
classical_to_state_f32 = classical_to_state
state_to_classical_f32 = state_to_classical
classical_to_delaunay_f32 = classical_to_delaunay
delaunay_to_classical_f32 = delaunay_to_classical
flight_path_angle_f32 = flight_path_angle
radius_at_true_f32 = radius_at_true
speed_at_true_f32 = speed_at_true
true_at_radius_f32 = true_at_radius
equinoctial_to_state_f32 = equinoctial_to_state
state_to_equinoctial_f32 = state_to_equinoctial
classical_to_equinoctial_f32 = classical_to_equinoctial
equinoctial_to_classical_f32 = equinoctial_to_classical
mean_longitude_from_true_f32 = mean_longitude_from_true
eccentric_longitude_from_mean_f32 = eccentric_longitude_from_mean
true_longitude_from_mean_f32 = true_longitude_from_mean
lambert_f32 = lambert
lambert_multi_f32 = lambert_multi
lambert_min_energy_f32 = lambert_min_energy
lambert_parabolic_time_f32 = lambert_parabolic_time
lambert_izzo_f32 = lambert_izzo
lambert_izzo_multi_f32 = lambert_izzo_multi
universal_anomaly_f32 = universal_anomaly
propagate_f32 = propagate
cr3bp_mass_ratio_f32 = cr3bp_mass_ratio
cr3bp_acceleration_f32 = cr3bp_acceleration
jacobi_constant_f32 = jacobi_constant
lagrange_points_f32 = lagrange_points
cr3bp_angular_rate_f32 = cr3bp_angular_rate
cr3bp_to_si_f32 = cr3bp_to_si
cr3bp_from_si_f32 = cr3bp_from_si
cr3bp_time_to_si_f32 = cr3bp_time_to_si
cr3bp_time_from_si_f32 = cr3bp_time_from_si
state_transition_matrix_f32 = state_transition_matrix
propagate_covariance_f32 = propagate_covariance
propagate_covariance_with_noise_f32 = propagate_covariance_with_noise
propagate_j2_secular_f32 = propagate_j2_secular

@dataclass(frozen=True)
class Tle:
    satnum: int
    classification: str
    designator: str
    epoch_year: int
    epoch_day: float
    ndot: float
    nddot: float
    bstar: float
    ephemeris_type: int
    element_number: int
    inclination: float
    raan: float
    eccentricity: float
    arg_perigee: float
    mean_anomaly: float
    mean_motion: float
    rev_number: int

class Sgp4: ...

def tle_checksum(line: str) -> int: ...
def parse_tle(line1: str, line2: str) -> Tle: ...
def sgp4_init(tle: Tle, gravity: str = "wgs72") -> Sgp4: ...

cw_state_transition_f32 = cw_state_transition
cw_propagate_f32 = cw_propagate
cw_two_impulse_f32 = cw_two_impulse
hill_drift_per_orbit_f32 = hill_drift_per_orbit
hill_drift_rate_f32 = hill_drift_rate
edelbaum_delta_v_f32 = edelbaum_delta_v
edelbaum_start_yaw_f32 = edelbaum_start_yaw
constant_acceleration_time_f32 = constant_acceleration_time
oberth_excess_speed_f32 = oberth_excess_speed
ground_track_shift_f32 = ground_track_shift
repeat_ground_track_semi_major_axis_f32 = repeat_ground_track_semi_major_axis

# Native double buffer objects (array, memoryview, NumPy or another buffer exporter).
def eccentric_from_mean_batch(mean_anomaly: object, e: object, out: object) -> None: ...
def true_from_mean_batch(mean_anomaly: object, e: object, out: object) -> None: ...
def stumpff_c2_batch(psi: object, out: object) -> None: ...
def cr3bp_angular_rate_batch(mu_total: object, a: object, out: object) -> None: ...
