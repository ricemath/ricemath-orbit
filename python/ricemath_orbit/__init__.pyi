from dataclasses import dataclass
from enum import IntEnum

from ._errors import OrbitError as OrbitError
from ._functions import __all__ as __all__

__version__: str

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

def true_from_eccentric(eccentric_anomaly: float, e: float) -> float: ...

true_from_eccentric_f32 = true_from_eccentric

def eccentric_from_true(true_anomaly: float, e: float) -> float: ...

eccentric_from_true_f32 = eccentric_from_true

def mean_from_eccentric(eccentric_anomaly: float, e: float) -> float: ...

mean_from_eccentric_f32 = mean_from_eccentric

def true_from_hyperbolic(hyperbolic_anomaly: float, e: float) -> float: ...

true_from_hyperbolic_f32 = true_from_hyperbolic

def hyperbolic_from_true(true_anomaly: float, e: float) -> float: ...

hyperbolic_from_true_f32 = hyperbolic_from_true

def mean_from_hyperbolic(hyperbolic_anomaly: float, e: float) -> float: ...

mean_from_hyperbolic_f32 = mean_from_hyperbolic

def eccentric_from_mean(mean_anomaly: float, e: float) -> float: ...

eccentric_from_mean_f32 = eccentric_from_mean

def hyperbolic_from_mean(mean_anomaly: float, e: float) -> float: ...

hyperbolic_from_mean_f32 = hyperbolic_from_mean

def true_from_parabolic_mean(mean_anomaly: float) -> float: ...

true_from_parabolic_mean_f32 = true_from_parabolic_mean

def parabolic_mean_from_true(true_anomaly: float) -> float: ...

parabolic_mean_from_true_f32 = parabolic_mean_from_true

def true_from_mean(mean_anomaly: float, e: float) -> float: ...

true_from_mean_f32 = true_from_mean

def stumpff_c2(psi: float) -> float: ...

stumpff_c2_f32 = stumpff_c2

def stumpff_c3(psi: float) -> float: ...

stumpff_c3_f32 = stumpff_c3

def j2_rates(a: float, e: float, i: float, mu: float, j2: float, r_eq: float) -> J2Rates: ...

j2_rates_f32 = j2_rates

def hohmann(r1: float, r2: float, mu: float) -> Hohmann: ...

hohmann_f32 = hohmann

def bielliptic(r1: float, rb: float, r2: float, mu: float) -> BiElliptic: ...

bielliptic_f32 = bielliptic

def plane_change(v: float, angle: float) -> float: ...

plane_change_f32 = plane_change

def combined_plane_change(v1: float, v2: float, angle: float) -> float: ...

combined_plane_change_f32 = combined_plane_change

def sun_synchronous_inclination(
    a: float, e: float, raan_dot: float, mu: float, j2: float, r_eq: float
) -> float: ...

sun_synchronous_inclination_f32 = sun_synchronous_inclination

def nodal_period(a: float, e: float, i: float, mu: float, j2: float, r_eq: float) -> float: ...

nodal_period_f32 = nodal_period

def apsidal_period(a: float, e: float, i: float, mu: float, j2: float, r_eq: float) -> float: ...

apsidal_period_f32 = apsidal_period

def sun_synchronous_semi_major_axis(
    e: float, i: float, raan_dot: float, mu: float, j2: float, r_eq: float
) -> float: ...

sun_synchronous_semi_major_axis_f32 = sun_synchronous_semi_major_axis

def time_of_flight(p: float, e: float, nu1: float, nu2: float, mu: float) -> float: ...

time_of_flight_f32 = time_of_flight

def true_at_time(p: float, e: float, nu0: float, dt: float, mu: float) -> float: ...

true_at_time_f32 = true_at_time

def departure_delta_v(r: float, v_inf: float, mu: float) -> float: ...

departure_delta_v_f32 = departure_delta_v

def rendezvous_phase_angle(r1: float, r2: float, mu: float) -> float: ...

rendezvous_phase_angle_f32 = rendezvous_phase_angle

def phasing(r: float, phase: float, revs: int, mu: float) -> Hohmann: ...

phasing_f32 = phasing
