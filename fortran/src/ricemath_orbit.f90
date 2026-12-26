! Fortran binding of the ricemath orbit C library (capi/include/ricemath_orbit.h).
! Generated layer over iso_c_binding: C interfaces, then one subroutine per C function.
! Every subroutine ends with "status" (0 = success) and an optional "detail".
module ricemath_orbit
  use, intrinsic :: iso_c_binding
  implicit none
  private
  integer, parameter, public :: dp = c_double
  integer, parameter, public :: sp = c_float
  integer, parameter, public :: orbit_ok = 0, orbit_invalid_input = 1, orbit_no_value = 2
  integer, parameter, public :: orbit_no_convergence = 3, orbit_null_pointer = 4
  integer, parameter, public :: orbit_panic = 5, orbit_unknown_error = 6
  integer, parameter, public :: orbit_prograde = 0, orbit_retrograde = 1
  integer, parameter, public :: orbit_wgs72 = 0, orbit_wgs84 = 1
  type, bind(C), public :: orbit_error_detail
    integer(c_int32_t) :: code; integer(c_int32_t) :: set; integer(c_int64_t) :: expected; integer(c_int64_t) :: found
    integer(c_int64_t) :: index; real(c_double) :: expected_value; real(c_double) :: found_value
    character(kind=c_char) :: field(32); character(kind=c_char) :: reason(128)
  end type orbit_error_detail
  type, bind(C), public :: orbit_vector
    real(c_double) :: v(3)
  end type orbit_vector
  type, bind(C), public :: orbit_vector_f32
    real(c_float) :: v(3)
  end type orbit_vector_f32
  type, bind(C), public :: orbit_pair
    real(c_double) :: axis; real(c_double) :: time
  end type orbit_pair
  type, bind(C), public :: orbit_pair_f32
    real(c_float) :: axis; real(c_float) :: time
  end type orbit_pair_f32
  type, bind(C), public :: orbit_delaunay
    real(c_double) :: big_l; real(c_double) :: big_g; real(c_double) :: big_h; real(c_double) :: l; real(c_double) :: g
    real(c_double) :: h
  end type orbit_delaunay
  type, bind(C), public :: orbit_delaunay_f32
    real(c_float) :: big_l; real(c_float) :: big_g; real(c_float) :: big_h; real(c_float) :: l; real(c_float) :: g
    real(c_float) :: h
  end type orbit_delaunay_f32
  type, bind(C), public :: orbit_tle
    integer(c_int32_t) :: satnum; integer(c_int8_t) :: classification; integer(c_int8_t) :: designator(8)
    integer(c_int32_t) :: epoch_year; real(c_double) :: epoch_day; real(c_double) :: ndot; real(c_double) :: nddot
    real(c_double) :: bstar; integer(c_int8_t) :: ephemeris_type; integer(c_int32_t) :: element_number
    real(c_double) :: inclination; real(c_double) :: raan; real(c_double) :: eccentricity; real(c_double) :: arg_perigee
    real(c_double) :: mean_anomaly; real(c_double) :: mean_motion; integer(c_int32_t) :: rev_number
  end type orbit_tle
  type, bind(C), public :: orbit_sgp4
    integer(c_int64_t) :: words(64)
  end type orbit_sgp4
  type, bind(C), public :: orbit_state
    real(c_double) :: r(3); real(c_double) :: v(3)
  end type orbit_state
  type, bind(C), public :: orbit_state_f32
    real(c_float) :: r(3); real(c_float) :: v(3)
  end type orbit_state_f32
  type, bind(C), public :: orbit_classical
    real(c_double) :: p; real(c_double) :: e; real(c_double) :: i; real(c_double) :: raan; real(c_double) :: argp
    real(c_double) :: nu
  end type orbit_classical
  type, bind(C), public :: orbit_classical_f32
    real(c_float) :: p; real(c_float) :: e; real(c_float) :: i; real(c_float) :: raan; real(c_float) :: argp
    real(c_float) :: nu
  end type orbit_classical_f32
  type, bind(C), public :: orbit_equinoctial
    real(c_double) :: p; real(c_double) :: f; real(c_double) :: g; real(c_double) :: h; real(c_double) :: k; real(c_double) :: l
  end type orbit_equinoctial
  type, bind(C), public :: orbit_equinoctial_f32
    real(c_float) :: p; real(c_float) :: f; real(c_float) :: g; real(c_float) :: h; real(c_float) :: k; real(c_float) :: l
  end type orbit_equinoctial_f32
  type, bind(C), public :: orbit_lambert_result
    real(c_double) :: v1(3); real(c_double) :: v2(3)
  end type orbit_lambert_result
  type, bind(C), public :: orbit_lambert_result_f32
    real(c_float) :: v1(3); real(c_float) :: v2(3)
  end type orbit_lambert_result_f32
  type, bind(C), public :: orbit_hohmann_result
    real(c_double) :: dv1; real(c_double) :: dv2; real(c_double) :: tof
  end type orbit_hohmann_result
  type, bind(C), public :: orbit_hohmann_result_f32
    real(c_float) :: dv1; real(c_float) :: dv2; real(c_float) :: tof
  end type orbit_hohmann_result_f32
  type, bind(C), public :: orbit_bielliptic_result
    real(c_double) :: dv1; real(c_double) :: dv2; real(c_double) :: dv3; real(c_double) :: tof
  end type orbit_bielliptic_result
  type, bind(C), public :: orbit_bielliptic_result_f32
    real(c_float) :: dv1; real(c_float) :: dv2; real(c_float) :: dv3; real(c_float) :: tof
  end type orbit_bielliptic_result_f32
  type, bind(C), public :: orbit_j2_rates_result
    real(c_double) :: raan_dot; real(c_double) :: argp_dot; real(c_double) :: mean_anomaly_dot
  end type orbit_j2_rates_result
  type, bind(C), public :: orbit_j2_rates_result_f32
    real(c_float) :: raan_dot; real(c_float) :: argp_dot; real(c_float) :: mean_anomaly_dot
  end type orbit_j2_rates_result_f32
  type, bind(C), public :: orbit_lagrange
    real(c_double) :: l1(3); real(c_double) :: l2(3); real(c_double) :: l3(3); real(c_double) :: l4(3); real(c_double) :: l5(3)
  end type orbit_lagrange
  type, bind(C), public :: orbit_lagrange_f32
    real(c_float) :: l1(3); real(c_float) :: l2(3); real(c_float) :: l3(3); real(c_float) :: l4(3); real(c_float) :: l5(3)
  end type orbit_lagrange_f32
  interface
    function c_error_kind(code) bind(C, name="rm_orbit_error_kind") result(k)
      import; integer(c_int32_t), value :: code; integer(c_int32_t) :: k
    end function c_error_kind
    function c_error_kind_name(code) bind(C, name="rm_orbit_error_kind_name") result(p)
      import; integer(c_int32_t), value :: code; type(c_ptr) :: p
    end function c_error_kind_name
    function c_version() bind(C, name="rm_orbit_version") result(p)
      import; type(c_ptr) :: p
    end function c_version
    function c_strlen(p) bind(C, name="strlen") result(n)
      import; type(c_ptr), value :: p; integer(c_size_t) :: n
    end function c_strlen
    function c_true_from_eccentric(eccentric_anomaly, e, out, detail) bind(C, name="rm_orbit_true_from_eccentric") result(code)
      import; real(c_double), value :: eccentric_anomaly; real(c_double), value :: e; real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_true_from_eccentric
    function c_true_from_eccentric_f32(eccentric_anomaly, e, out, detail) &
      bind(C, name="rm_orbit_true_from_eccentric_f32") result(code)
      import; real(c_float), value :: eccentric_anomaly; real(c_float), value :: e; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_true_from_eccentric_f32
    function c_eccentric_from_true(true_anomaly, e, out, detail) bind(C, name="rm_orbit_eccentric_from_true") result(code)
      import; real(c_double), value :: true_anomaly; real(c_double), value :: e; real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_eccentric_from_true
    function c_eccentric_from_true_f32(true_anomaly, e, out, detail) bind(C, name="rm_orbit_eccentric_from_true_f32") result(code)
      import; real(c_float), value :: true_anomaly; real(c_float), value :: e; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_eccentric_from_true_f32
    function c_mean_from_eccentric(eccentric_anomaly, e, out, detail) bind(C, name="rm_orbit_mean_from_eccentric") result(code)
      import; real(c_double), value :: eccentric_anomaly; real(c_double), value :: e; real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_mean_from_eccentric
    function c_mean_from_eccentric_f32(eccentric_anomaly, e, out, detail) &
      bind(C, name="rm_orbit_mean_from_eccentric_f32") result(code)
      import; real(c_float), value :: eccentric_anomaly; real(c_float), value :: e; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_mean_from_eccentric_f32
    function c_true_from_hyperbolic(hyperbolic_anomaly, e, out, detail) bind(C, name="rm_orbit_true_from_hyperbolic") result(code)
      import; real(c_double), value :: hyperbolic_anomaly; real(c_double), value :: e; real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_true_from_hyperbolic
    function c_true_from_hyperbolic_f32(hyperbolic_anomaly, e, out, detail) &
      bind(C, name="rm_orbit_true_from_hyperbolic_f32") result(code)
      import; real(c_float), value :: hyperbolic_anomaly; real(c_float), value :: e; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_true_from_hyperbolic_f32
    function c_hyperbolic_from_true(true_anomaly, e, out, detail) bind(C, name="rm_orbit_hyperbolic_from_true") result(code)
      import; real(c_double), value :: true_anomaly; real(c_double), value :: e; real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_hyperbolic_from_true
    function c_hyperbolic_from_true_f32(true_anomaly, e, out, detail) bind(C, name="rm_orbit_hyperbolic_from_true_f32") result(code)
      import; real(c_float), value :: true_anomaly; real(c_float), value :: e; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_hyperbolic_from_true_f32
    function c_mean_from_hyperbolic(hyperbolic_anomaly, e, out, detail) bind(C, name="rm_orbit_mean_from_hyperbolic") result(code)
      import; real(c_double), value :: hyperbolic_anomaly; real(c_double), value :: e; real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_mean_from_hyperbolic
    function c_mean_from_hyperbolic_f32(hyperbolic_anomaly, e, out, detail) &
      bind(C, name="rm_orbit_mean_from_hyperbolic_f32") result(code)
      import; real(c_float), value :: hyperbolic_anomaly; real(c_float), value :: e; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_mean_from_hyperbolic_f32
    function c_eccentric_from_mean(mean_anomaly, e, out, detail) bind(C, name="rm_orbit_eccentric_from_mean") result(code)
      import; real(c_double), value :: mean_anomaly; real(c_double), value :: e; real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_eccentric_from_mean
    function c_eccentric_from_mean_f32(mean_anomaly, e, out, detail) bind(C, name="rm_orbit_eccentric_from_mean_f32") result(code)
      import; real(c_float), value :: mean_anomaly; real(c_float), value :: e; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_eccentric_from_mean_f32
    function c_hyperbolic_from_mean(mean_anomaly, e, out, detail) bind(C, name="rm_orbit_hyperbolic_from_mean") result(code)
      import; real(c_double), value :: mean_anomaly; real(c_double), value :: e; real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_hyperbolic_from_mean
    function c_hyperbolic_from_mean_f32(mean_anomaly, e, out, detail) bind(C, name="rm_orbit_hyperbolic_from_mean_f32") result(code)
      import; real(c_float), value :: mean_anomaly; real(c_float), value :: e; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_hyperbolic_from_mean_f32
    function c_true_from_parabolic_mean(mean_anomaly, out, detail) bind(C, name="rm_orbit_true_from_parabolic_mean") result(code)
      import; real(c_double), value :: mean_anomaly; real(c_double), intent(out) :: out;
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_true_from_parabolic_mean
    function c_true_from_parabolic_mean_f32(mean_anomaly, out, detail) &
      bind(C, name="rm_orbit_true_from_parabolic_mean_f32") result(code)
      import; real(c_float), value :: mean_anomaly; real(c_float), intent(out) :: out;
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_true_from_parabolic_mean_f32
    function c_parabolic_mean_from_true(true_anomaly, out, detail) bind(C, name="rm_orbit_parabolic_mean_from_true") result(code)
      import; real(c_double), value :: true_anomaly; real(c_double), intent(out) :: out;
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_parabolic_mean_from_true
    function c_parabolic_mean_from_true_f32(true_anomaly, out, detail) &
      bind(C, name="rm_orbit_parabolic_mean_from_true_f32") result(code)
      import; real(c_float), value :: true_anomaly; real(c_float), intent(out) :: out;
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_parabolic_mean_from_true_f32
    function c_true_from_mean(mean_anomaly, e, out, detail) bind(C, name="rm_orbit_true_from_mean") result(code)
      import; real(c_double), value :: mean_anomaly; real(c_double), value :: e; real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_true_from_mean
    function c_true_from_mean_f32(mean_anomaly, e, out, detail) bind(C, name="rm_orbit_true_from_mean_f32") result(code)
      import; real(c_float), value :: mean_anomaly; real(c_float), value :: e; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_true_from_mean_f32
    function c_stumpff_c2(psi, out, detail) bind(C, name="rm_orbit_stumpff_c2") result(code)
      import; real(c_double), value :: psi; real(c_double), intent(out) :: out;
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_stumpff_c2
    function c_stumpff_c2_f32(psi, out, detail) bind(C, name="rm_orbit_stumpff_c2_f32") result(code)
      import; real(c_float), value :: psi; real(c_float), intent(out) :: out;
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_stumpff_c2_f32
    function c_stumpff_c3(psi, out, detail) bind(C, name="rm_orbit_stumpff_c3") result(code)
      import; real(c_double), value :: psi; real(c_double), intent(out) :: out;
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_stumpff_c3
    function c_stumpff_c3_f32(psi, out, detail) bind(C, name="rm_orbit_stumpff_c3_f32") result(code)
      import; real(c_float), value :: psi; real(c_float), intent(out) :: out;
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_stumpff_c3_f32
    function c_classical_to_state(elements, mu, out, detail) bind(C, name="rm_orbit_classical_to_state") result(code)
      import; type(orbit_classical), intent(in) :: elements; real(c_double), value :: mu; type(orbit_state), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_classical_to_state
    function c_classical_to_state_f32(elements, mu, out, detail) bind(C, name="rm_orbit_classical_to_state_f32") result(code)
      import; type(orbit_classical_f32), intent(in) :: elements; real(c_float), value :: mu;
      type(orbit_state_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_classical_to_state_f32
    function c_state_to_classical(state, mu, out, detail) bind(C, name="rm_orbit_state_to_classical") result(code)
      import; type(orbit_state), intent(in) :: state; real(c_double), value :: mu; type(orbit_classical), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_state_to_classical
    function c_state_to_classical_f32(state, mu, out, detail) bind(C, name="rm_orbit_state_to_classical_f32") result(code)
      import; type(orbit_state_f32), intent(in) :: state; real(c_float), value :: mu; type(orbit_classical_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_state_to_classical_f32
    function c_equinoctial_to_state(elements, mu, out, detail) bind(C, name="rm_orbit_equinoctial_to_state") result(code)
      import; type(orbit_equinoctial), intent(in) :: elements; real(c_double), value :: mu; type(orbit_state), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_equinoctial_to_state
    function c_equinoctial_to_state_f32(elements, mu, out, detail) bind(C, name="rm_orbit_equinoctial_to_state_f32") result(code)
      import; type(orbit_equinoctial_f32), intent(in) :: elements; real(c_float), value :: mu;
      type(orbit_state_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_equinoctial_to_state_f32
    function c_state_to_equinoctial(state, mu, out, detail) bind(C, name="rm_orbit_state_to_equinoctial") result(code)
      import; type(orbit_state), intent(in) :: state; real(c_double), value :: mu; type(orbit_equinoctial), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_state_to_equinoctial
    function c_state_to_equinoctial_f32(state, mu, out, detail) bind(C, name="rm_orbit_state_to_equinoctial_f32") result(code)
      import; type(orbit_state_f32), intent(in) :: state; real(c_float), value :: mu;
      type(orbit_equinoctial_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_state_to_equinoctial_f32
    function c_classical_to_equinoctial(elements, out, detail) bind(C, name="rm_orbit_classical_to_equinoctial") result(code)
      import; type(orbit_classical), intent(in) :: elements; type(orbit_equinoctial), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_classical_to_equinoctial
    function c_classical_to_equinoctial_f32(elements, out, detail) &
      bind(C, name="rm_orbit_classical_to_equinoctial_f32") result(code)
      import; type(orbit_classical_f32), intent(in) :: elements; type(orbit_equinoctial_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_classical_to_equinoctial_f32
    function c_equinoctial_to_classical(elements, out, detail) bind(C, name="rm_orbit_equinoctial_to_classical") result(code)
      import; type(orbit_equinoctial), intent(in) :: elements; type(orbit_classical), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_equinoctial_to_classical
    function c_equinoctial_to_classical_f32(elements, out, detail) &
      bind(C, name="rm_orbit_equinoctial_to_classical_f32") result(code)
      import; type(orbit_equinoctial_f32), intent(in) :: elements; type(orbit_classical_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_equinoctial_to_classical_f32
    function c_propagate(state, dt, mu, out, detail) bind(C, name="rm_orbit_propagate") result(code)
      import; type(orbit_state), intent(in) :: state; real(c_double), value :: dt; real(c_double), value :: mu
      type(orbit_state), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_propagate
    function c_propagate_f32(state, dt, mu, out, detail) bind(C, name="rm_orbit_propagate_f32") result(code)
      import; type(orbit_state_f32), intent(in) :: state; real(c_float), value :: dt; real(c_float), value :: mu
      type(orbit_state_f32), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail;
      integer(c_int32_t) :: code
    end function c_propagate_f32
    function c_j2_rates(a, e, i, mu, j2, r_eq, out, detail) bind(C, name="rm_orbit_j2_rates") result(code)
      import; real(c_double), value :: a; real(c_double), value :: e; real(c_double), value :: i; real(c_double), value :: mu
      real(c_double), value :: j2; real(c_double), value :: r_eq; type(orbit_j2_rates_result), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_j2_rates
    function c_j2_rates_f32(a, e, i, mu, j2, r_eq, out, detail) bind(C, name="rm_orbit_j2_rates_f32") result(code)
      import; real(c_float), value :: a; real(c_float), value :: e; real(c_float), value :: i; real(c_float), value :: mu
      real(c_float), value :: j2; real(c_float), value :: r_eq; type(orbit_j2_rates_result_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_j2_rates_f32
    function c_hohmann(r1, r2, mu, out, detail) bind(C, name="rm_orbit_hohmann") result(code)
      import; real(c_double), value :: r1; real(c_double), value :: r2; real(c_double), value :: mu
      type(orbit_hohmann_result), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_hohmann
    function c_hohmann_f32(r1, r2, mu, out, detail) bind(C, name="rm_orbit_hohmann_f32") result(code)
      import; real(c_float), value :: r1; real(c_float), value :: r2; real(c_float), value :: mu
      type(orbit_hohmann_result_f32), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_hohmann_f32
    function c_bielliptic(r1, rb, r2, mu, out, detail) bind(C, name="rm_orbit_bielliptic") result(code)
      import; real(c_double), value :: r1; real(c_double), value :: rb; real(c_double), value :: r2; real(c_double), value :: mu
      type(orbit_bielliptic_result), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_bielliptic
    function c_bielliptic_f32(r1, rb, r2, mu, out, detail) bind(C, name="rm_orbit_bielliptic_f32") result(code)
      import; real(c_float), value :: r1; real(c_float), value :: rb; real(c_float), value :: r2; real(c_float), value :: mu
      type(orbit_bielliptic_result_f32), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_bielliptic_f32
    function c_plane_change(v, angle, out, detail) bind(C, name="rm_orbit_plane_change") result(code)
      import; real(c_double), value :: v; real(c_double), value :: angle; real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_plane_change
    function c_plane_change_f32(v, angle, out, detail) bind(C, name="rm_orbit_plane_change_f32") result(code)
      import; real(c_float), value :: v; real(c_float), value :: angle; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_plane_change_f32
    function c_combined_plane_change(v1, v2, angle, out, detail) bind(C, name="rm_orbit_combined_plane_change") result(code)
      import; real(c_double), value :: v1; real(c_double), value :: v2; real(c_double), value :: angle
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_combined_plane_change
    function c_combined_plane_change_f32(v1, v2, angle, out, detail) bind(C, name="rm_orbit_combined_plane_change_f32") result(code)
      import; real(c_float), value :: v1; real(c_float), value :: v2; real(c_float), value :: angle;
      real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_combined_plane_change_f32
    function c_universal_anomaly(r0, rv0, alpha, dt, mu, out, detail) bind(C, name="rm_orbit_universal_anomaly") result(code)
      import; real(c_double), value :: r0; real(c_double), value :: rv0; real(c_double), value :: alpha; real(c_double), value :: dt
      real(c_double), value :: mu; real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_universal_anomaly
    function c_universal_anomaly_f32(r0, rv0, alpha, dt, mu, out, detail) &
      bind(C, name="rm_orbit_universal_anomaly_f32") result(code)
      import; real(c_float), value :: r0; real(c_float), value :: rv0; real(c_float), value :: alpha; real(c_float), value :: dt
      real(c_float), value :: mu; real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_universal_anomaly_f32
    function c_sun_synchronous_inclination(a, e, raan_dot, mu, j2, r_eq, out, detail) &
      bind(C, name="rm_orbit_sun_synchronous_inclination") result(code)
      import; real(c_double), value :: a; real(c_double), value :: e; real(c_double), value :: raan_dot; real(c_double), value :: mu
      real(c_double), value :: j2; real(c_double), value :: r_eq; real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_sun_synchronous_inclination
    function c_sun_synchronous_inclination_f32(a, e, raan_dot, mu, j2, r_eq, out, detail) &
      bind(C, name="rm_orbit_sun_synchronous_inclination_f32") result(code)
      import; real(c_float), value :: a; real(c_float), value :: e; real(c_float), value :: raan_dot; real(c_float), value :: mu
      real(c_float), value :: j2; real(c_float), value :: r_eq; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_sun_synchronous_inclination_f32
    function c_lambert(r1, r2, tof, mu, direction, out, detail) bind(C, name="rm_orbit_lambert") result(code)
      import; real(c_double), intent(in) :: r1(3); real(c_double), intent(in) :: r2(3); real(c_double), value :: tof
      real(c_double), value :: mu; integer(c_int32_t), value :: direction; type(orbit_lambert_result), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_lambert
    function c_lambert_f32(r1, r2, tof, mu, direction, out, detail) bind(C, name="rm_orbit_lambert_f32") result(code)
      import; real(c_float), intent(in) :: r1(3); real(c_float), intent(in) :: r2(3); real(c_float), value :: tof
      real(c_float), value :: mu; integer(c_int32_t), value :: direction; type(orbit_lambert_result_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_lambert_f32
    function c_nodal_period(a, e, i, mu, j2, r_eq, out, detail) bind(C, name="rm_orbit_nodal_period") result(code)
      import; real(c_double), value :: a; real(c_double), value :: e; real(c_double), value :: i; real(c_double), value :: mu
      real(c_double), value :: j2; real(c_double), value :: r_eq; real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_nodal_period
    function c_nodal_period_f32(a, e, i, mu, j2, r_eq, out, detail) bind(C, name="rm_orbit_nodal_period_f32") result(code)
      import; real(c_float), value :: a; real(c_float), value :: e; real(c_float), value :: i; real(c_float), value :: mu
      real(c_float), value :: j2; real(c_float), value :: r_eq; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_nodal_period_f32
    function c_apsidal_period(a, e, i, mu, j2, r_eq, out, detail) bind(C, name="rm_orbit_apsidal_period") result(code)
      import; real(c_double), value :: a; real(c_double), value :: e; real(c_double), value :: i; real(c_double), value :: mu
      real(c_double), value :: j2; real(c_double), value :: r_eq; real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_apsidal_period
    function c_apsidal_period_f32(a, e, i, mu, j2, r_eq, out, detail) bind(C, name="rm_orbit_apsidal_period_f32") result(code)
      import; real(c_float), value :: a; real(c_float), value :: e; real(c_float), value :: i; real(c_float), value :: mu
      real(c_float), value :: j2; real(c_float), value :: r_eq; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_apsidal_period_f32
    function c_sun_synchronous_semi_major_axis(e, i, raan_dot, mu, j2, r_eq, out, detail) &
      bind(C, name="rm_orbit_sun_synchronous_semi_major_axis") result(code)
      import; real(c_double), value :: e; real(c_double), value :: i; real(c_double), value :: raan_dot; real(c_double), value :: mu
      real(c_double), value :: j2; real(c_double), value :: r_eq; real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_sun_synchronous_semi_major_axis
    function c_sun_synchronous_semi_major_axis_f32(e, i, raan_dot, mu, j2, r_eq, out, detail) &
      bind(C, name="rm_orbit_sun_synchronous_semi_major_axis_f32") result(code)
      import; real(c_float), value :: e; real(c_float), value :: i; real(c_float), value :: raan_dot; real(c_float), value :: mu
      real(c_float), value :: j2; real(c_float), value :: r_eq; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_sun_synchronous_semi_major_axis_f32
    function c_time_of_flight(p, e, nu1, nu2, mu, out, detail) bind(C, name="rm_orbit_time_of_flight") result(code)
      import; real(c_double), value :: p; real(c_double), value :: e; real(c_double), value :: nu1; real(c_double), value :: nu2
      real(c_double), value :: mu; real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_time_of_flight
    function c_time_of_flight_f32(p, e, nu1, nu2, mu, out, detail) bind(C, name="rm_orbit_time_of_flight_f32") result(code)
      import; real(c_float), value :: p; real(c_float), value :: e; real(c_float), value :: nu1; real(c_float), value :: nu2
      real(c_float), value :: mu; real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_time_of_flight_f32
    function c_true_at_time(p, e, nu0, dt, mu, out, detail) bind(C, name="rm_orbit_true_at_time") result(code)
      import; real(c_double), value :: p; real(c_double), value :: e; real(c_double), value :: nu0; real(c_double), value :: dt
      real(c_double), value :: mu; real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_true_at_time
    function c_true_at_time_f32(p, e, nu0, dt, mu, out, detail) bind(C, name="rm_orbit_true_at_time_f32") result(code)
      import; real(c_float), value :: p; real(c_float), value :: e; real(c_float), value :: nu0; real(c_float), value :: dt
      real(c_float), value :: mu; real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_true_at_time_f32
    function c_departure_delta_v(r, v_inf, mu, out, detail) bind(C, name="rm_orbit_departure_delta_v") result(code)
      import; real(c_double), value :: r; real(c_double), value :: v_inf; real(c_double), value :: mu
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_departure_delta_v
    function c_departure_delta_v_f32(r, v_inf, mu, out, detail) bind(C, name="rm_orbit_departure_delta_v_f32") result(code)
      import; real(c_float), value :: r; real(c_float), value :: v_inf; real(c_float), value :: mu;
      real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_departure_delta_v_f32
    function c_rendezvous_phase_angle(r1, r2, mu, out, detail) bind(C, name="rm_orbit_rendezvous_phase_angle") result(code)
      import; real(c_double), value :: r1; real(c_double), value :: r2; real(c_double), value :: mu;
      real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_rendezvous_phase_angle
    function c_rendezvous_phase_angle_f32(r1, r2, mu, out, detail) bind(C, name="rm_orbit_rendezvous_phase_angle_f32") result(code)
      import; real(c_float), value :: r1; real(c_float), value :: r2; real(c_float), value :: mu; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_rendezvous_phase_angle_f32
    function c_phasing(r, phase, revs, mu, out, detail) bind(C, name="rm_orbit_phasing") result(code)
      import; real(c_double), value :: r; real(c_double), value :: phase; integer(c_int32_t), value :: revs;
      real(c_double), value :: mu
      type(orbit_hohmann_result), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_phasing
    function c_phasing_f32(r, phase, revs, mu, out, detail) bind(C, name="rm_orbit_phasing_f32") result(code)
      import; real(c_float), value :: r; real(c_float), value :: phase; integer(c_int32_t), value :: revs;
      real(c_float), value :: mu
      type(orbit_hohmann_result_f32), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_phasing_f32
    function c_cw_state_transition(n, t, out, detail) &
        bind(C, name="rm_orbit_cw_state_transition") result(code)
      import
      real(c_double), value :: n
      real(c_double), value :: t
      real(c_double), intent(out) :: out(36); type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cw_state_transition
    function c_cw_state_transition_f32(n, t, out, detail) &
        bind(C, name="rm_orbit_cw_state_transition_f32") result(code)
      import
      real(c_float), value :: n
      real(c_float), value :: t
      real(c_float), intent(out) :: out(36); type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cw_state_transition_f32
    function c_cw_propagate(state, n, t, out, detail) &
        bind(C, name="rm_orbit_cw_propagate") result(code)
      import
      type(orbit_state), intent(in) :: state
      real(c_double), value :: n
      real(c_double), value :: t
      type(orbit_state), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cw_propagate
    function c_cw_propagate_f32(state, n, t, out, detail) &
        bind(C, name="rm_orbit_cw_propagate_f32") result(code)
      import
      type(orbit_state_f32), intent(in) :: state
      real(c_float), value :: n
      real(c_float), value :: t
      type(orbit_state_f32), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cw_propagate_f32
    function c_cw_two_impulse(state, n, tof, out, detail) &
        bind(C, name="rm_orbit_cw_two_impulse") result(code)
      import
      type(orbit_state), intent(in) :: state
      real(c_double), value :: n
      real(c_double), value :: tof
      type(orbit_lambert_result), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cw_two_impulse
    function c_cw_two_impulse_f32(state, n, tof, out, detail) &
        bind(C, name="rm_orbit_cw_two_impulse_f32") result(code)
      import
      type(orbit_state_f32), intent(in) :: state
      real(c_float), value :: n
      real(c_float), value :: tof
      type(orbit_lambert_result_f32), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cw_two_impulse_f32
    function c_hill_drift_per_orbit(da, out, detail) &
        bind(C, name="rm_orbit_hill_drift_per_orbit") result(code)
      import
      real(c_double), value :: da
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_hill_drift_per_orbit
    function c_hill_drift_per_orbit_f32(da, out, detail) &
        bind(C, name="rm_orbit_hill_drift_per_orbit_f32") result(code)
      import
      real(c_float), value :: da
      real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_hill_drift_per_orbit_f32
    function c_hill_drift_rate(n, da, out, detail) &
        bind(C, name="rm_orbit_hill_drift_rate") result(code)
      import
      real(c_double), value :: n
      real(c_double), value :: da
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_hill_drift_rate
    function c_hill_drift_rate_f32(n, da, out, detail) &
        bind(C, name="rm_orbit_hill_drift_rate_f32") result(code)
      import
      real(c_float), value :: n
      real(c_float), value :: da
      real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_hill_drift_rate_f32
    function c_edelbaum_delta_v(v0, vf, di, out, detail) &
        bind(C, name="rm_orbit_edelbaum_delta_v") result(code)
      import
      real(c_double), value :: v0
      real(c_double), value :: vf
      real(c_double), value :: di
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_edelbaum_delta_v
    function c_edelbaum_delta_v_f32(v0, vf, di, out, detail) &
        bind(C, name="rm_orbit_edelbaum_delta_v_f32") result(code)
      import
      real(c_float), value :: v0
      real(c_float), value :: vf
      real(c_float), value :: di
      real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_edelbaum_delta_v_f32
    function c_edelbaum_start_yaw(v0, vf, di, out, detail) &
        bind(C, name="rm_orbit_edelbaum_start_yaw") result(code)
      import
      real(c_double), value :: v0
      real(c_double), value :: vf
      real(c_double), value :: di
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_edelbaum_start_yaw
    function c_edelbaum_start_yaw_f32(v0, vf, di, out, detail) &
        bind(C, name="rm_orbit_edelbaum_start_yaw_f32") result(code)
      import
      real(c_float), value :: v0
      real(c_float), value :: vf
      real(c_float), value :: di
      real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_edelbaum_start_yaw_f32
    function c_constant_acceleration_time(dv, a, out, detail) &
        bind(C, name="rm_orbit_constant_acceleration_time") result(code)
      import
      real(c_double), value :: dv
      real(c_double), value :: a
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_constant_acceleration_time
    function c_constant_acceleration_time_f32(dv, a, out, detail) &
        bind(C, name="rm_orbit_constant_acceleration_time_f32") result(code)
      import
      real(c_float), value :: dv
      real(c_float), value :: a
      real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_constant_acceleration_time_f32
    function c_oberth_excess_speed(v_inf, dv, rp, mu, out, detail) &
        bind(C, name="rm_orbit_oberth_excess_speed") result(code)
      import
      real(c_double), value :: v_inf
      real(c_double), value :: dv
      real(c_double), value :: rp
      real(c_double), value :: mu
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_oberth_excess_speed
    function c_oberth_excess_speed_f32(v_inf, dv, rp, mu, out, detail) &
        bind(C, name="rm_orbit_oberth_excess_speed_f32") result(code)
      import
      real(c_float), value :: v_inf
      real(c_float), value :: dv
      real(c_float), value :: rp
      real(c_float), value :: mu
      real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_oberth_excess_speed_f32
    function c_ground_track_shift(period, omega, out, detail) &
        bind(C, name="rm_orbit_ground_track_shift") result(code)
      import
      real(c_double), value :: period
      real(c_double), value :: omega
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_ground_track_shift
    function c_ground_track_shift_f32(period, omega, out, detail) &
        bind(C, name="rm_orbit_ground_track_shift_f32") result(code)
      import
      real(c_float), value :: period
      real(c_float), value :: omega
      real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_ground_track_shift_f32
    function c_repeat_ground_track_semi_major_axis(revs, days, omega, mu, out, detail) &
        bind(C, name="rm_orbit_repeat_ground_track_semi_major_axis") result(code)
      import
      integer(c_int32_t), value :: revs
      integer(c_int32_t), value :: days
      real(c_double), value :: omega
      real(c_double), value :: mu
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_repeat_ground_track_semi_major_axis
    function c_repeat_ground_track_semi_major_axis_f32(revs, days, omega, mu, out, detail) &
        bind(C, name="rm_orbit_repeat_ground_track_semi_major_axis_f32") result(code)
      import
      integer(c_int32_t), value :: revs
      integer(c_int32_t), value :: days
      real(c_float), value :: omega
      real(c_float), value :: mu
      real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_repeat_ground_track_semi_major_axis_f32
    function c_flight_path_angle(e, nu, out, detail) bind(C, name="rm_orbit_flight_path_angle") result(code)
      import; real(c_double), value :: e; real(c_double), value :: nu; real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_flight_path_angle
    function c_flight_path_angle_f32(e, nu, out, detail) bind(C, name="rm_orbit_flight_path_angle_f32") result(code)
      import; real(c_float), value :: e; real(c_float), value :: nu; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_flight_path_angle_f32
    function c_radius_at_true(p, e, nu, out, detail) bind(C, name="rm_orbit_radius_at_true") result(code)
      import; real(c_double), value :: p; real(c_double), value :: e; real(c_double), value :: nu;
      real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_radius_at_true
    function c_radius_at_true_f32(p, e, nu, out, detail) bind(C, name="rm_orbit_radius_at_true_f32") result(code)
      import; real(c_float), value :: p; real(c_float), value :: e; real(c_float), value :: nu; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_radius_at_true_f32
    function c_speed_at_true(p, e, nu, mu, out, detail) bind(C, name="rm_orbit_speed_at_true") result(code)
      import; real(c_double), value :: p; real(c_double), value :: e; real(c_double), value :: nu; real(c_double), value :: mu
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_speed_at_true
    function c_speed_at_true_f32(p, e, nu, mu, out, detail) bind(C, name="rm_orbit_speed_at_true_f32") result(code)
      import; real(c_float), value :: p; real(c_float), value :: e; real(c_float), value :: nu; real(c_float), value :: mu
      real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_speed_at_true_f32
    function c_true_at_radius(p, e, r, out, detail) bind(C, name="rm_orbit_true_at_radius") result(code)
      import; real(c_double), value :: p; real(c_double), value :: e; real(c_double), value :: r; real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_true_at_radius
    function c_true_at_radius_f32(p, e, r, out, detail) bind(C, name="rm_orbit_true_at_radius_f32") result(code)
      import; real(c_float), value :: p; real(c_float), value :: e; real(c_float), value :: r; real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_true_at_radius_f32
    function c_mean_longitude_from_true(f, g, true_longitude, out, detail) &
      bind(C, name="rm_orbit_mean_longitude_from_true") result(code)
      import; real(c_double), value :: f; real(c_double), value :: g; real(c_double), value :: true_longitude
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_mean_longitude_from_true
    function c_mean_longitude_from_true_f32(f, g, true_longitude, out, detail) &
      bind(C, name="rm_orbit_mean_longitude_from_true_f32") result(code)
      import; real(c_float), value :: f; real(c_float), value :: g; real(c_float), value :: true_longitude
      real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_mean_longitude_from_true_f32
    function c_eccentric_longitude_from_mean(f, g, mean_longitude, out, detail) &
      bind(C, name="rm_orbit_eccentric_longitude_from_mean") result(code)
      import; real(c_double), value :: f; real(c_double), value :: g; real(c_double), value :: mean_longitude
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_eccentric_longitude_from_mean
    function c_eccentric_longitude_from_mean_f32(f, g, mean_longitude, out, detail) &
      bind(C, name="rm_orbit_eccentric_longitude_from_mean_f32") result(code)
      import; real(c_float), value :: f; real(c_float), value :: g; real(c_float), value :: mean_longitude
      real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_eccentric_longitude_from_mean_f32
    function c_true_longitude_from_mean(f, g, mean_longitude, out, detail) &
      bind(C, name="rm_orbit_true_longitude_from_mean") result(code)
      import; real(c_double), value :: f; real(c_double), value :: g; real(c_double), value :: mean_longitude
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_true_longitude_from_mean
    function c_true_longitude_from_mean_f32(f, g, mean_longitude, out, detail) &
      bind(C, name="rm_orbit_true_longitude_from_mean_f32") result(code)
      import; real(c_float), value :: f; real(c_float), value :: g; real(c_float), value :: mean_longitude
      real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_true_longitude_from_mean_f32
    function c_propagate_j2_secular(elements, dt, mu, j2, r_eq, out, detail) &
      bind(C, name="rm_orbit_propagate_j2_secular") result(code)
      import; type(orbit_classical), intent(in) :: elements; real(c_double), value :: dt; real(c_double), value :: mu
      real(c_double), value :: j2; real(c_double), value :: r_eq; type(orbit_classical), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_propagate_j2_secular
    function c_propagate_j2_secular_f32(elements, dt, mu, j2, r_eq, out, detail) &
      bind(C, name="rm_orbit_propagate_j2_secular_f32") result(code)
      import; type(orbit_classical_f32), intent(in) :: elements; real(c_float), value :: dt; real(c_float), value :: mu
      real(c_float), value :: j2; real(c_float), value :: r_eq; type(orbit_classical_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_propagate_j2_secular_f32
    function c_add(a, b, out, detail) bind(C, name="rm_orbit_add") result(code)
      import; real(c_double), intent(in) :: a(3); real(c_double), intent(in) :: b(3); type(orbit_vector), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_add
    function c_add_f32(a, b, out, detail) bind(C, name="rm_orbit_add_f32") result(code)
      import; real(c_float), intent(in) :: a(3); real(c_float), intent(in) :: b(3); type(orbit_vector_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_add_f32
    function c_sub(a, b, out, detail) bind(C, name="rm_orbit_sub") result(code)
      import; real(c_double), intent(in) :: a(3); real(c_double), intent(in) :: b(3); type(orbit_vector), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_sub
    function c_sub_f32(a, b, out, detail) bind(C, name="rm_orbit_sub_f32") result(code)
      import; real(c_float), intent(in) :: a(3); real(c_float), intent(in) :: b(3); type(orbit_vector_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_sub_f32
    function c_scale(s, a, out, detail) bind(C, name="rm_orbit_scale") result(code)
      import; real(c_double), value :: s; real(c_double), intent(in) :: a(3); type(orbit_vector), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_scale
    function c_scale_f32(s, a, out, detail) bind(C, name="rm_orbit_scale_f32") result(code)
      import; real(c_float), value :: s; real(c_float), intent(in) :: a(3); type(orbit_vector_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_scale_f32
    function c_dot(a, b, out, detail) bind(C, name="rm_orbit_dot") result(code)
      import; real(c_double), intent(in) :: a(3); real(c_double), intent(in) :: b(3); real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_dot
    function c_dot_f32(a, b, out, detail) bind(C, name="rm_orbit_dot_f32") result(code)
      import; real(c_float), intent(in) :: a(3); real(c_float), intent(in) :: b(3); real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_dot_f32
    function c_cross(a, b, out, detail) bind(C, name="rm_orbit_cross") result(code)
      import; real(c_double), intent(in) :: a(3); real(c_double), intent(in) :: b(3); type(orbit_vector), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_cross
    function c_cross_f32(a, b, out, detail) bind(C, name="rm_orbit_cross_f32") result(code)
      import; real(c_float), intent(in) :: a(3); real(c_float), intent(in) :: b(3); type(orbit_vector_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_cross_f32
    function c_norm(a, out, detail) bind(C, name="rm_orbit_norm") result(code)
      import; real(c_double), intent(in) :: a(3); real(c_double), intent(out) :: out;
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_norm
    function c_norm_f32(a, out, detail) bind(C, name="rm_orbit_norm_f32") result(code)
      import; real(c_float), intent(in) :: a(3); real(c_float), intent(out) :: out;
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_norm_f32
    function c_classical_to_delaunay(elements, mu, out, detail) bind(C, name="rm_orbit_classical_to_delaunay") result(code)
      import; type(orbit_classical), intent(in) :: elements; real(c_double), value :: mu; type(orbit_delaunay), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_classical_to_delaunay
    function c_classical_to_delaunay_f32(elements, mu, out, detail) bind(C, name="rm_orbit_classical_to_delaunay_f32") result(code)
      import; type(orbit_classical_f32), intent(in) :: elements; real(c_float), value :: mu
      type(orbit_delaunay_f32), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail;
      integer(c_int32_t) :: code
    end function c_classical_to_delaunay_f32
    function c_delaunay_to_classical(d, mu, out, detail) bind(C, name="rm_orbit_delaunay_to_classical") result(code)
      import; type(orbit_delaunay), intent(in) :: d; real(c_double), value :: mu; type(orbit_classical), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_delaunay_to_classical
    function c_delaunay_to_classical_f32(d, mu, out, detail) bind(C, name="rm_orbit_delaunay_to_classical_f32") result(code)
      import; type(orbit_delaunay_f32), intent(in) :: d; real(c_float), value :: mu; type(orbit_classical_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_delaunay_to_classical_f32
    function c_lambert_multi(r1, r2, tof, mu, direction, revs, right_branch, out, detail) &
      bind(C, name="rm_orbit_lambert_multi") result(code)
      import; real(c_double), intent(in) :: r1(3); real(c_double), intent(in) :: r2(3); real(c_double), value :: tof
      real(c_double), value :: mu; integer(c_int32_t), value :: direction; integer(c_int32_t), value :: revs
      integer(c_int32_t), value :: right_branch; type(orbit_lambert_result), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_lambert_multi
    function c_lambert_multi_f32(r1, r2, tof, mu, direction, revs, right_branch, out, detail) &
      bind(C, name="rm_orbit_lambert_multi_f32") result(code)
      import; real(c_float), intent(in) :: r1(3); real(c_float), intent(in) :: r2(3); real(c_float), value :: tof
      real(c_float), value :: mu; integer(c_int32_t), value :: direction; integer(c_int32_t), value :: revs
      integer(c_int32_t), value :: right_branch; type(orbit_lambert_result_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_lambert_multi_f32
    function c_lambert_izzo(r1, r2, tof, mu, direction, out, detail) bind(C, name="rm_orbit_lambert_izzo") result(code)
      import; real(c_double), intent(in) :: r1(3); real(c_double), intent(in) :: r2(3); real(c_double), value :: tof
      real(c_double), value :: mu; integer(c_int32_t), value :: direction; type(orbit_lambert_result), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_lambert_izzo
    function c_lambert_izzo_f32(r1, r2, tof, mu, direction, out, detail) bind(C, name="rm_orbit_lambert_izzo_f32") result(code)
      import; real(c_float), intent(in) :: r1(3); real(c_float), intent(in) :: r2(3); real(c_float), value :: tof
      real(c_float), value :: mu; integer(c_int32_t), value :: direction; type(orbit_lambert_result_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_lambert_izzo_f32
    function c_lambert_izzo_multi(r1, r2, tof, mu, direction, revs, right_branch, out, detail) &
      bind(C, name="rm_orbit_lambert_izzo_multi") result(code)
      import; real(c_double), intent(in) :: r1(3); real(c_double), intent(in) :: r2(3); real(c_double), value :: tof
      real(c_double), value :: mu; integer(c_int32_t), value :: direction; integer(c_int32_t), value :: revs
      integer(c_int32_t), value :: right_branch; type(orbit_lambert_result), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_lambert_izzo_multi
    function c_lambert_izzo_multi_f32(r1, r2, tof, mu, direction, revs, right_branch, out, &
      & detail) bind(C, name="rm_orbit_lambert_izzo_multi_f32") result(code)
      import; real(c_float), intent(in) :: r1(3); real(c_float), intent(in) :: r2(3); real(c_float), value :: tof
      real(c_float), value :: mu; integer(c_int32_t), value :: direction; integer(c_int32_t), value :: revs
      integer(c_int32_t), value :: right_branch; type(orbit_lambert_result_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_lambert_izzo_multi_f32
    function c_lambert_min_energy(r1, r2, mu, direction, out, detail) bind(C, name="rm_orbit_lambert_min_energy") result(code)
      import; real(c_double), intent(in) :: r1(3); real(c_double), intent(in) :: r2(3); real(c_double), value :: mu
      integer(c_int32_t), value :: direction; type(orbit_pair), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_lambert_min_energy
    function c_lambert_min_energy_f32(r1, r2, mu, direction, out, detail) &
      bind(C, name="rm_orbit_lambert_min_energy_f32") result(code)
      import; real(c_float), intent(in) :: r1(3); real(c_float), intent(in) :: r2(3); real(c_float), value :: mu
      integer(c_int32_t), value :: direction; type(orbit_pair_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_lambert_min_energy_f32
    function c_lambert_parabolic_time(r1, r2, mu, direction, out, detail) &
      bind(C, name="rm_orbit_lambert_parabolic_time") result(code)
      import; real(c_double), intent(in) :: r1(3); real(c_double), intent(in) :: r2(3); real(c_double), value :: mu
      integer(c_int32_t), value :: direction; real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_lambert_parabolic_time
    function c_lambert_parabolic_time_f32(r1, r2, mu, direction, out, detail) &
      bind(C, name="rm_orbit_lambert_parabolic_time_f32") result(code)
      import; real(c_float), intent(in) :: r1(3); real(c_float), intent(in) :: r2(3); real(c_float), value :: mu
      integer(c_int32_t), value :: direction; real(c_float), intent(out) :: out;
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_lambert_parabolic_time_f32
    function c_tle_checksum(line, len, out, detail) bind(C, name="rm_orbit_tle_checksum") result(code)
      import; character(kind=c_char), intent(in) :: line(*); integer(c_int64_t), value :: len; integer(c_int8_t), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_tle_checksum
    function c_parse_tle(line1, len1, line2, len2, out, detail) bind(C, name="rm_orbit_parse_tle") result(code)
      import; character(kind=c_char), intent(in) :: line1(*); integer(c_int64_t), value :: len1
      character(kind=c_char), intent(in) :: line2(*); integer(c_int64_t), value :: len2; type(orbit_tle), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_parse_tle
    function c_sgp4_init(tle, gravity, out, detail) bind(C, name="rm_orbit_sgp4_init") result(code)
      import; type(orbit_tle), intent(in) :: tle; integer(c_int32_t), value :: gravity; type(orbit_sgp4), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_sgp4_init
    function c_sgp4_propagate(model, minutes, out, detail) bind(C, name="rm_orbit_sgp4_propagate") result(code)
      import; type(orbit_sgp4), intent(in) :: model; real(c_double), value :: minutes; type(orbit_state), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail; integer(c_int32_t) :: code
    end function c_sgp4_propagate
    function c_cr3bp_mass_ratio(m1, m2, out, detail) &
        bind(C, name="rm_orbit_cr3bp_mass_ratio") result(code)
      import
      real(c_double), value :: m1
      real(c_double), value :: m2
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_mass_ratio
    function c_cr3bp_mass_ratio_f32(m1, m2, out, detail) &
        bind(C, name="rm_orbit_cr3bp_mass_ratio_f32") result(code)
      import
      real(c_float), value :: m1
      real(c_float), value :: m2
      real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_mass_ratio_f32
    function c_cr3bp_angular_rate(mu_total, a, out, detail) &
        bind(C, name="rm_orbit_cr3bp_angular_rate") result(code)
      import
      real(c_double), value :: mu_total
      real(c_double), value :: a
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_angular_rate
    function c_cr3bp_angular_rate_f32(mu_total, a, out, detail) &
        bind(C, name="rm_orbit_cr3bp_angular_rate_f32") result(code)
      import
      real(c_float), value :: mu_total
      real(c_float), value :: a
      real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_angular_rate_f32
    function c_cr3bp_time_to_si(t, n, out, detail) &
        bind(C, name="rm_orbit_cr3bp_time_to_si") result(code)
      import
      real(c_double), value :: t
      real(c_double), value :: n
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_time_to_si
    function c_cr3bp_time_to_si_f32(t, n, out, detail) &
        bind(C, name="rm_orbit_cr3bp_time_to_si_f32") result(code)
      import
      real(c_float), value :: t
      real(c_float), value :: n
      real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_time_to_si_f32
    function c_cr3bp_time_from_si(t, n, out, detail) &
        bind(C, name="rm_orbit_cr3bp_time_from_si") result(code)
      import
      real(c_double), value :: t
      real(c_double), value :: n
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_time_from_si
    function c_cr3bp_time_from_si_f32(t, n, out, detail) &
        bind(C, name="rm_orbit_cr3bp_time_from_si_f32") result(code)
      import
      real(c_float), value :: t
      real(c_float), value :: n
      real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_time_from_si_f32
    function c_lagrange_points(m, out, detail) &
        bind(C, name="rm_orbit_lagrange_points") result(code)
      import
      real(c_double), value :: m
      type(orbit_lagrange), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_lagrange_points
    function c_lagrange_points_f32(m, out, detail) &
        bind(C, name="rm_orbit_lagrange_points_f32") result(code)
      import
      real(c_float), value :: m
      type(orbit_lagrange_f32), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_lagrange_points_f32
    function c_cr3bp_to_si(state, a, n, out, detail) &
        bind(C, name="rm_orbit_cr3bp_to_si") result(code)
      import
      type(orbit_state), intent(in) :: state
      real(c_double), value :: a
      real(c_double), value :: n
      type(orbit_state), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_to_si
    function c_cr3bp_to_si_f32(state, a, n, out, detail) &
        bind(C, name="rm_orbit_cr3bp_to_si_f32") result(code)
      import
      type(orbit_state_f32), intent(in) :: state
      real(c_float), value :: a
      real(c_float), value :: n
      type(orbit_state_f32), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_to_si_f32
    function c_cr3bp_from_si(state, a, n, out, detail) &
        bind(C, name="rm_orbit_cr3bp_from_si") result(code)
      import
      type(orbit_state), intent(in) :: state
      real(c_double), value :: a
      real(c_double), value :: n
      type(orbit_state), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_from_si
    function c_cr3bp_from_si_f32(state, a, n, out, detail) &
        bind(C, name="rm_orbit_cr3bp_from_si_f32") result(code)
      import
      type(orbit_state_f32), intent(in) :: state
      real(c_float), value :: a
      real(c_float), value :: n
      type(orbit_state_f32), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_from_si_f32
    function c_cr3bp_acceleration(r, v, m, out, detail) &
        bind(C, name="rm_orbit_cr3bp_acceleration") result(code)
      import
      real(c_double), intent(in) :: r(3)
      real(c_double), intent(in) :: v(3)
      real(c_double), value :: m
      type(orbit_vector), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_acceleration
    function c_cr3bp_acceleration_f32(r, v, m, out, detail) &
        bind(C, name="rm_orbit_cr3bp_acceleration_f32") result(code)
      import
      real(c_float), intent(in) :: r(3)
      real(c_float), intent(in) :: v(3)
      real(c_float), value :: m
      type(orbit_vector_f32), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_acceleration_f32
    function c_jacobi_constant(r, v, m, out, detail) &
        bind(C, name="rm_orbit_jacobi_constant") result(code)
      import
      real(c_double), intent(in) :: r(3)
      real(c_double), intent(in) :: v(3)
      real(c_double), value :: m
      real(c_double), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_constant
    function c_jacobi_constant_f32(r, v, m, out, detail) &
        bind(C, name="rm_orbit_jacobi_constant_f32") result(code)
      import
      real(c_float), intent(in) :: r(3)
      real(c_float), intent(in) :: v(3)
      real(c_float), value :: m
      real(c_float), intent(out) :: out; type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_constant_f32
    function c_state_transition_matrix(state, dt, mu, out, detail) &
        bind(C, name="rm_orbit_state_transition_matrix") result(code)
      import
      type(orbit_state), intent(in) :: state
      real(c_double), value :: dt
      real(c_double), value :: mu
      real(c_double), intent(out) :: out(36); type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_state_transition_matrix
    function c_state_transition_matrix_f32(state, dt, mu, out, detail) &
        bind(C, name="rm_orbit_state_transition_matrix_f32") result(code)
      import
      type(orbit_state_f32), intent(in) :: state
      real(c_float), value :: dt
      real(c_float), value :: mu
      real(c_float), intent(out) :: out(36); type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_state_transition_matrix_f32
    function c_propagate_covariance(state, cov, dt, mu, out, detail) &
        bind(C, name="rm_orbit_propagate_covariance") result(code)
      import
      type(orbit_state), intent(in) :: state
      real(c_double), intent(in) :: cov(36)
      real(c_double), value :: dt
      real(c_double), value :: mu
      real(c_double), intent(out) :: out(36); type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_propagate_covariance
    function c_propagate_covariance_f32(state, cov, dt, mu, out, detail) &
        bind(C, name="rm_orbit_propagate_covariance_f32") result(code)
      import
      type(orbit_state_f32), intent(in) :: state
      real(c_float), intent(in) :: cov(36)
      real(c_float), value :: dt
      real(c_float), value :: mu
      real(c_float), intent(out) :: out(36); type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_propagate_covariance_f32
    function c_propagate_covariance_with_noise(state, cov, noise, dt, mu, out, detail) &
        bind(C, name="rm_orbit_propagate_covariance_with_noise") result(code)
      import
      type(orbit_state), intent(in) :: state
      real(c_double), intent(in) :: cov(36)
      real(c_double), intent(in) :: noise(36)
      real(c_double), value :: dt
      real(c_double), value :: mu
      real(c_double), intent(out) :: out(36); type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_propagate_covariance_with_noise
    function c_propagate_covariance_with_noise_f32(state, cov, noise, dt, mu, out, detail) &
        bind(C, name="rm_orbit_propagate_covariance_with_noise_f32") result(code)
      import
      type(orbit_state_f32), intent(in) :: state
      real(c_float), intent(in) :: cov(36)
      real(c_float), intent(in) :: noise(36)
      real(c_float), value :: dt
      real(c_float), value :: mu
      real(c_float), intent(out) :: out(36); type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_propagate_covariance_with_noise_f32
  end interface
  interface orbit_true_from_eccentric; module procedure orbit_true_from_eccentric_f64, orbit_true_from_eccentric_f32;
  end interface orbit_true_from_eccentric
  interface orbit_eccentric_from_true; module procedure orbit_eccentric_from_true_f64, orbit_eccentric_from_true_f32;
  end interface orbit_eccentric_from_true
  interface orbit_mean_from_eccentric; module procedure orbit_mean_from_eccentric_f64, orbit_mean_from_eccentric_f32;
  end interface orbit_mean_from_eccentric
  interface orbit_true_from_hyperbolic; module procedure orbit_true_from_hyperbolic_f64, orbit_true_from_hyperbolic_f32;
  end interface orbit_true_from_hyperbolic
  interface orbit_hyperbolic_from_true; module procedure orbit_hyperbolic_from_true_f64, orbit_hyperbolic_from_true_f32;
  end interface orbit_hyperbolic_from_true
  interface orbit_mean_from_hyperbolic; module procedure orbit_mean_from_hyperbolic_f64, orbit_mean_from_hyperbolic_f32;
  end interface orbit_mean_from_hyperbolic
  interface orbit_eccentric_from_mean; module procedure orbit_eccentric_from_mean_f64, orbit_eccentric_from_mean_f32;
  end interface orbit_eccentric_from_mean
  interface orbit_hyperbolic_from_mean; module procedure orbit_hyperbolic_from_mean_f64, orbit_hyperbolic_from_mean_f32;
  end interface orbit_hyperbolic_from_mean
  interface orbit_true_from_parabolic_mean;
  module procedure orbit_true_from_parabolic_mean_f64, orbit_true_from_parabolic_mean_f32;
  end interface orbit_true_from_parabolic_mean
  interface orbit_parabolic_mean_from_true;
  module procedure orbit_parabolic_mean_from_true_f64, orbit_parabolic_mean_from_true_f32;
  end interface orbit_parabolic_mean_from_true
  interface orbit_true_from_mean; module procedure orbit_true_from_mean_f64, orbit_true_from_mean_f32;
  end interface orbit_true_from_mean
  interface orbit_stumpff_c2; module procedure orbit_stumpff_c2_f64, orbit_stumpff_c2_f32; end interface orbit_stumpff_c2
  interface orbit_stumpff_c3; module procedure orbit_stumpff_c3_f64, orbit_stumpff_c3_f32; end interface orbit_stumpff_c3
  interface orbit_classical_to_state; module procedure orbit_classical_to_state_f64, orbit_classical_to_state_f32;
  end interface orbit_classical_to_state
  interface orbit_state_to_classical; module procedure orbit_state_to_classical_f64, orbit_state_to_classical_f32;
  end interface orbit_state_to_classical
  interface orbit_equinoctial_to_state; module procedure orbit_equinoctial_to_state_f64, orbit_equinoctial_to_state_f32;
  end interface orbit_equinoctial_to_state
  interface orbit_state_to_equinoctial; module procedure orbit_state_to_equinoctial_f64, orbit_state_to_equinoctial_f32;
  end interface orbit_state_to_equinoctial
  interface orbit_classical_to_equinoctial;
  module procedure orbit_classical_to_equinoctial_f64, orbit_classical_to_equinoctial_f32;
  end interface orbit_classical_to_equinoctial
  interface orbit_equinoctial_to_classical;
  module procedure orbit_equinoctial_to_classical_f64, orbit_equinoctial_to_classical_f32;
  end interface orbit_equinoctial_to_classical
  interface orbit_propagate; module procedure orbit_propagate_f64, orbit_propagate_f32; end interface orbit_propagate
  interface orbit_j2_rates; module procedure orbit_j2_rates_f64, orbit_j2_rates_f32; end interface orbit_j2_rates
  interface orbit_hohmann; module procedure orbit_hohmann_f64, orbit_hohmann_f32; end interface orbit_hohmann
  interface orbit_bielliptic; module procedure orbit_bielliptic_f64, orbit_bielliptic_f32; end interface orbit_bielliptic
  interface orbit_plane_change; module procedure orbit_plane_change_f64, orbit_plane_change_f32; end interface orbit_plane_change
  interface orbit_combined_plane_change; module procedure orbit_combined_plane_change_f64, orbit_combined_plane_change_f32;
  end interface orbit_combined_plane_change
  interface orbit_universal_anomaly; module procedure orbit_universal_anomaly_f64, orbit_universal_anomaly_f32;
  end interface orbit_universal_anomaly
  interface orbit_sun_synchronous_inclination;
  module procedure orbit_sun_synchronous_inclination_f64, orbit_sun_synchronous_inclination_f32;
  end interface orbit_sun_synchronous_inclination
  interface orbit_lambert; module procedure orbit_lambert_f64, orbit_lambert_f32; end interface orbit_lambert
  interface orbit_nodal_period; module procedure orbit_nodal_period_f64, orbit_nodal_period_f32; end interface orbit_nodal_period
  interface orbit_apsidal_period; module procedure orbit_apsidal_period_f64, orbit_apsidal_period_f32;
  end interface orbit_apsidal_period
  interface orbit_sun_synchronous_semi_major_axis;
  module procedure orbit_sun_synchronous_semi_major_axis_f64, orbit_sun_synchronous_semi_major_axis_f32;
  end interface orbit_sun_synchronous_semi_major_axis
  interface orbit_time_of_flight; module procedure orbit_time_of_flight_f64, orbit_time_of_flight_f32;
  end interface orbit_time_of_flight
  interface orbit_true_at_time; module procedure orbit_true_at_time_f64, orbit_true_at_time_f32; end interface orbit_true_at_time
  interface orbit_departure_delta_v; module procedure orbit_departure_delta_v_f64, orbit_departure_delta_v_f32;
  end interface orbit_departure_delta_v
  interface orbit_rendezvous_phase_angle; module procedure orbit_rendezvous_phase_angle_f64, orbit_rendezvous_phase_angle_f32;
  end interface orbit_rendezvous_phase_angle
  interface orbit_phasing; module procedure orbit_phasing_f64, orbit_phasing_f32; end interface orbit_phasing
  interface orbit_cw_state_transition
    module procedure orbit_cw_state_transition_f64, orbit_cw_state_transition_f32
  end interface orbit_cw_state_transition
  interface orbit_cw_propagate
    module procedure orbit_cw_propagate_f64, orbit_cw_propagate_f32
  end interface orbit_cw_propagate
  interface orbit_cw_two_impulse
    module procedure orbit_cw_two_impulse_f64, orbit_cw_two_impulse_f32
  end interface orbit_cw_two_impulse
  interface orbit_hill_drift_per_orbit
    module procedure orbit_hill_drift_per_orbit_f64, orbit_hill_drift_per_orbit_f32
  end interface orbit_hill_drift_per_orbit
  interface orbit_hill_drift_rate
    module procedure orbit_hill_drift_rate_f64, orbit_hill_drift_rate_f32
  end interface orbit_hill_drift_rate
  interface orbit_edelbaum_delta_v
    module procedure orbit_edelbaum_delta_v_f64, orbit_edelbaum_delta_v_f32
  end interface orbit_edelbaum_delta_v
  interface orbit_edelbaum_start_yaw
    module procedure orbit_edelbaum_start_yaw_f64, orbit_edelbaum_start_yaw_f32
  end interface orbit_edelbaum_start_yaw
  interface orbit_constant_acceleration_time
    module procedure orbit_constant_acceleration_time_f64, orbit_constant_acceleration_time_f32
  end interface orbit_constant_acceleration_time
  interface orbit_oberth_excess_speed
    module procedure orbit_oberth_excess_speed_f64, orbit_oberth_excess_speed_f32
  end interface orbit_oberth_excess_speed
  interface orbit_ground_track_shift
    module procedure orbit_ground_track_shift_f64, orbit_ground_track_shift_f32
  end interface orbit_ground_track_shift
  interface orbit_repeat_ground_track_semi_major_axis
    module procedure orbit_repeat_ground_track_semi_major_axis_f64, orbit_repeat_ground_track_semi_major_axis_f32
  end interface orbit_repeat_ground_track_semi_major_axis
  interface orbit_flight_path_angle; module procedure orbit_flight_path_angle_f64, orbit_flight_path_angle_f32;
  end interface orbit_flight_path_angle
  interface orbit_radius_at_true; module procedure orbit_radius_at_true_f64, orbit_radius_at_true_f32;
  end interface orbit_radius_at_true
  interface orbit_speed_at_true; module procedure orbit_speed_at_true_f64, orbit_speed_at_true_f32;
  end interface orbit_speed_at_true
  interface orbit_true_at_radius; module procedure orbit_true_at_radius_f64, orbit_true_at_radius_f32;
  end interface orbit_true_at_radius
  interface orbit_mean_longitude_from_true;
  module procedure orbit_mean_longitude_from_true_f64, orbit_mean_longitude_from_true_f32;
  end interface orbit_mean_longitude_from_true
  interface orbit_eccentric_longitude_from_mean;
  module procedure orbit_eccentric_longitude_from_mean_f64, orbit_eccentric_longitude_from_mean_f32;
  end interface orbit_eccentric_longitude_from_mean
  interface orbit_true_longitude_from_mean;
  module procedure orbit_true_longitude_from_mean_f64, orbit_true_longitude_from_mean_f32;
  end interface orbit_true_longitude_from_mean
  interface orbit_propagate_j2_secular; module procedure orbit_propagate_j2_secular_f64, orbit_propagate_j2_secular_f32;
  end interface orbit_propagate_j2_secular
  interface orbit_add; module procedure orbit_add_f64, orbit_add_f32; end interface orbit_add
  interface orbit_sub; module procedure orbit_sub_f64, orbit_sub_f32; end interface orbit_sub
  interface orbit_scale; module procedure orbit_scale_f64, orbit_scale_f32; end interface orbit_scale
  interface orbit_dot; module procedure orbit_dot_f64, orbit_dot_f32; end interface orbit_dot
  interface orbit_cross; module procedure orbit_cross_f64, orbit_cross_f32; end interface orbit_cross
  interface orbit_norm; module procedure orbit_norm_f64, orbit_norm_f32; end interface orbit_norm
  interface orbit_classical_to_delaunay; module procedure orbit_classical_to_delaunay_f64, orbit_classical_to_delaunay_f32;
  end interface orbit_classical_to_delaunay
  interface orbit_delaunay_to_classical; module procedure orbit_delaunay_to_classical_f64, orbit_delaunay_to_classical_f32;
  end interface orbit_delaunay_to_classical
  interface orbit_lambert_multi; module procedure orbit_lambert_multi_f64, orbit_lambert_multi_f32;
  end interface orbit_lambert_multi
  interface orbit_lambert_izzo; module procedure orbit_lambert_izzo_f64, orbit_lambert_izzo_f32; end interface orbit_lambert_izzo
  interface orbit_lambert_izzo_multi; module procedure orbit_lambert_izzo_multi_f64, orbit_lambert_izzo_multi_f32;
  end interface orbit_lambert_izzo_multi
  interface orbit_lambert_min_energy; module procedure orbit_lambert_min_energy_f64, orbit_lambert_min_energy_f32;
  end interface orbit_lambert_min_energy
  interface orbit_lambert_parabolic_time; module procedure orbit_lambert_parabolic_time_f64, orbit_lambert_parabolic_time_f32;
  end interface orbit_lambert_parabolic_time
  public :: orbit_error_kind, orbit_error_kind_name, orbit_version
  public :: orbit_detail_reason, orbit_tle_checksum, orbit_parse_tle
  public :: orbit_sgp4_init, orbit_sgp4_propagate, orbit_true_from_eccentric
  public :: orbit_eccentric_from_true, orbit_mean_from_eccentric, orbit_true_from_hyperbolic
  public :: orbit_hyperbolic_from_true, orbit_mean_from_hyperbolic, orbit_eccentric_from_mean
  public :: orbit_hyperbolic_from_mean, orbit_true_from_parabolic_mean, orbit_parabolic_mean_from_true
  public :: orbit_true_from_mean, orbit_stumpff_c2, orbit_stumpff_c3
  public :: orbit_classical_to_state, orbit_state_to_classical, orbit_equinoctial_to_state
  public :: orbit_state_to_equinoctial, orbit_classical_to_equinoctial, orbit_equinoctial_to_classical
  public :: orbit_propagate, orbit_j2_rates, orbit_hohmann
  public :: orbit_bielliptic, orbit_plane_change, orbit_combined_plane_change
  public :: orbit_universal_anomaly, orbit_sun_synchronous_inclination, orbit_lambert
  public :: orbit_nodal_period, orbit_apsidal_period, orbit_sun_synchronous_semi_major_axis
  public :: orbit_time_of_flight, orbit_true_at_time, orbit_departure_delta_v
  public :: orbit_rendezvous_phase_angle, orbit_phasing, orbit_flight_path_angle
  public :: orbit_radius_at_true, orbit_speed_at_true, orbit_true_at_radius
  public :: orbit_mean_longitude_from_true, orbit_eccentric_longitude_from_mean, orbit_true_longitude_from_mean
  public :: orbit_propagate_j2_secular, orbit_add, orbit_sub
  public :: orbit_scale, orbit_dot, orbit_cross
  public :: orbit_norm, orbit_classical_to_delaunay, orbit_delaunay_to_classical
  public :: orbit_lambert_multi, orbit_lambert_izzo, orbit_lambert_izzo_multi
  public :: orbit_lambert_min_energy, orbit_lambert_parabolic_time
  public :: orbit_cw_state_transition, orbit_cw_propagate, orbit_cw_two_impulse, &
    & orbit_hill_drift_per_orbit, orbit_hill_drift_rate, orbit_edelbaum_delta_v, &
    & orbit_edelbaum_start_yaw, orbit_constant_acceleration_time, orbit_oberth_excess_speed, &
    & orbit_ground_track_shift, orbit_repeat_ground_track_semi_major_axis
  interface orbit_cr3bp_mass_ratio
    module procedure orbit_cr3bp_mass_ratio_f64, orbit_cr3bp_mass_ratio_f32
  end interface orbit_cr3bp_mass_ratio
  interface orbit_cr3bp_angular_rate
    module procedure orbit_cr3bp_angular_rate_f64, orbit_cr3bp_angular_rate_f32
  end interface orbit_cr3bp_angular_rate
  interface orbit_cr3bp_time_to_si
    module procedure orbit_cr3bp_time_to_si_f64, orbit_cr3bp_time_to_si_f32
  end interface orbit_cr3bp_time_to_si
  interface orbit_cr3bp_time_from_si
    module procedure orbit_cr3bp_time_from_si_f64, orbit_cr3bp_time_from_si_f32
  end interface orbit_cr3bp_time_from_si
  interface orbit_lagrange_points
    module procedure orbit_lagrange_points_f64, orbit_lagrange_points_f32
  end interface orbit_lagrange_points
  interface orbit_cr3bp_to_si
    module procedure orbit_cr3bp_to_si_f64, orbit_cr3bp_to_si_f32
  end interface orbit_cr3bp_to_si
  interface orbit_cr3bp_from_si
    module procedure orbit_cr3bp_from_si_f64, orbit_cr3bp_from_si_f32
  end interface orbit_cr3bp_from_si
  interface orbit_cr3bp_acceleration
    module procedure orbit_cr3bp_acceleration_f64, orbit_cr3bp_acceleration_f32
  end interface orbit_cr3bp_acceleration
  interface orbit_jacobi_constant
    module procedure orbit_jacobi_constant_f64, orbit_jacobi_constant_f32
  end interface orbit_jacobi_constant
  interface orbit_state_transition_matrix
    module procedure orbit_state_transition_matrix_f64, orbit_state_transition_matrix_f32
  end interface orbit_state_transition_matrix
  interface orbit_propagate_covariance
    module procedure orbit_propagate_covariance_f64, orbit_propagate_covariance_f32
  end interface orbit_propagate_covariance
  interface orbit_propagate_covariance_with_noise
    module procedure orbit_propagate_covariance_with_noise_f64, orbit_propagate_covariance_with_noise_f32
  end interface orbit_propagate_covariance_with_noise
  public :: orbit_cr3bp_mass_ratio, &
    & orbit_cr3bp_angular_rate, &
    & orbit_cr3bp_time_to_si, &
    & orbit_cr3bp_time_from_si, &
    & orbit_lagrange_points, &
    & orbit_cr3bp_to_si, &
    & orbit_cr3bp_from_si, &
    & orbit_cr3bp_acceleration, &
    & orbit_jacobi_constant, &
    & orbit_state_transition_matrix, &
    & orbit_propagate_covariance, &
    & orbit_propagate_covariance_with_noise
contains
  function c_string(p) result(s)
    type(c_ptr), intent(in) :: p; character(len=:), allocatable :: s; character(kind=c_char), pointer :: chars(:)
    integer :: i, n
    n = int(c_strlen(p))
    call c_f_pointer(p, chars, [n])
    allocate (character(len=n) :: s)
    do i = 1, n
      s(i:i) = chars(i)
    end do
  end function c_string
  !> Kind of a status code: 0 ok, 1 invalid input, 2 no value, 3 no convergence, 4 null pointer.
  function orbit_error_kind(code) result(k)
    integer, intent(in) :: code
    integer :: k
    k = int(c_error_kind(int(code, c_int32_t)))
  end function orbit_error_kind
  !> Plain name of the kind of a status code.
  function orbit_error_kind_name(code) result(s)
    integer, intent(in) :: code
    character(len=:), allocatable :: s
    s = c_string(c_error_kind_name(int(code, c_int32_t)))
  end function orbit_error_kind_name
  !> Version text of the C library.
  function orbit_version() result(s)
    character(len=:), allocatable :: s
    s = c_string(c_version())
  end function orbit_version
  !> Reason text of an error detail.
  function orbit_detail_reason(detail) result(s)
    type(orbit_error_detail), intent(in) :: detail; character(len=:), allocatable :: s
    integer :: i, n
    n = 0
    do i = 1, size(detail%reason)
      if (detail%reason(i) == c_null_char) exit
      n = i
    end do
    allocate (character(len=n) :: s)
    do i = 1, n
      s(i:i) = detail%reason(i)
    end do
  end function orbit_detail_reason
  subroutine orbit_true_from_eccentric_f64(eccentric_anomaly, e, out, status, detail)
    real(c_double), intent(in) :: eccentric_anomaly; real(c_double), intent(in) :: e; real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_true_from_eccentric(eccentric_anomaly, e, out, detail)
  end subroutine orbit_true_from_eccentric_f64
  subroutine orbit_true_from_eccentric_f32(eccentric_anomaly, e, out, status, detail)
    real(c_float), intent(in) :: eccentric_anomaly; real(c_float), intent(in) :: e; real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_true_from_eccentric_f32(eccentric_anomaly, e, out, detail)
  end subroutine orbit_true_from_eccentric_f32
  subroutine orbit_eccentric_from_true_f64(true_anomaly, e, out, status, detail)
    real(c_double), intent(in) :: true_anomaly; real(c_double), intent(in) :: e; real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_eccentric_from_true(true_anomaly, e, out, detail)
  end subroutine orbit_eccentric_from_true_f64
  subroutine orbit_eccentric_from_true_f32(true_anomaly, e, out, status, detail)
    real(c_float), intent(in) :: true_anomaly; real(c_float), intent(in) :: e; real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_eccentric_from_true_f32(true_anomaly, e, out, detail)
  end subroutine orbit_eccentric_from_true_f32
  subroutine orbit_mean_from_eccentric_f64(eccentric_anomaly, e, out, status, detail)
    real(c_double), intent(in) :: eccentric_anomaly; real(c_double), intent(in) :: e; real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_mean_from_eccentric(eccentric_anomaly, e, out, detail)
  end subroutine orbit_mean_from_eccentric_f64
  subroutine orbit_mean_from_eccentric_f32(eccentric_anomaly, e, out, status, detail)
    real(c_float), intent(in) :: eccentric_anomaly; real(c_float), intent(in) :: e; real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_mean_from_eccentric_f32(eccentric_anomaly, e, out, detail)
  end subroutine orbit_mean_from_eccentric_f32
  subroutine orbit_true_from_hyperbolic_f64(hyperbolic_anomaly, e, out, status, detail)
    real(c_double), intent(in) :: hyperbolic_anomaly; real(c_double), intent(in) :: e; real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_true_from_hyperbolic(hyperbolic_anomaly, e, out, detail)
  end subroutine orbit_true_from_hyperbolic_f64
  subroutine orbit_true_from_hyperbolic_f32(hyperbolic_anomaly, e, out, status, detail)
    real(c_float), intent(in) :: hyperbolic_anomaly; real(c_float), intent(in) :: e; real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_true_from_hyperbolic_f32(hyperbolic_anomaly, e, out, detail)
  end subroutine orbit_true_from_hyperbolic_f32
  subroutine orbit_hyperbolic_from_true_f64(true_anomaly, e, out, status, detail)
    real(c_double), intent(in) :: true_anomaly; real(c_double), intent(in) :: e; real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_hyperbolic_from_true(true_anomaly, e, out, detail)
  end subroutine orbit_hyperbolic_from_true_f64
  subroutine orbit_hyperbolic_from_true_f32(true_anomaly, e, out, status, detail)
    real(c_float), intent(in) :: true_anomaly; real(c_float), intent(in) :: e; real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_hyperbolic_from_true_f32(true_anomaly, e, out, detail)
  end subroutine orbit_hyperbolic_from_true_f32
  subroutine orbit_mean_from_hyperbolic_f64(hyperbolic_anomaly, e, out, status, detail)
    real(c_double), intent(in) :: hyperbolic_anomaly; real(c_double), intent(in) :: e; real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_mean_from_hyperbolic(hyperbolic_anomaly, e, out, detail)
  end subroutine orbit_mean_from_hyperbolic_f64
  subroutine orbit_mean_from_hyperbolic_f32(hyperbolic_anomaly, e, out, status, detail)
    real(c_float), intent(in) :: hyperbolic_anomaly; real(c_float), intent(in) :: e; real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_mean_from_hyperbolic_f32(hyperbolic_anomaly, e, out, detail)
  end subroutine orbit_mean_from_hyperbolic_f32
  subroutine orbit_eccentric_from_mean_f64(mean_anomaly, e, out, status, detail)
    real(c_double), intent(in) :: mean_anomaly; real(c_double), intent(in) :: e; real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_eccentric_from_mean(mean_anomaly, e, out, detail)
  end subroutine orbit_eccentric_from_mean_f64
  subroutine orbit_eccentric_from_mean_f32(mean_anomaly, e, out, status, detail)
    real(c_float), intent(in) :: mean_anomaly; real(c_float), intent(in) :: e; real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_eccentric_from_mean_f32(mean_anomaly, e, out, detail)
  end subroutine orbit_eccentric_from_mean_f32
  subroutine orbit_hyperbolic_from_mean_f64(mean_anomaly, e, out, status, detail)
    real(c_double), intent(in) :: mean_anomaly; real(c_double), intent(in) :: e; real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_hyperbolic_from_mean(mean_anomaly, e, out, detail)
  end subroutine orbit_hyperbolic_from_mean_f64
  subroutine orbit_hyperbolic_from_mean_f32(mean_anomaly, e, out, status, detail)
    real(c_float), intent(in) :: mean_anomaly; real(c_float), intent(in) :: e; real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_hyperbolic_from_mean_f32(mean_anomaly, e, out, detail)
  end subroutine orbit_hyperbolic_from_mean_f32
  subroutine orbit_true_from_parabolic_mean_f64(mean_anomaly, out, status, detail)
    real(c_double), intent(in) :: mean_anomaly; real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_true_from_parabolic_mean(mean_anomaly, out, detail)
  end subroutine orbit_true_from_parabolic_mean_f64
  subroutine orbit_true_from_parabolic_mean_f32(mean_anomaly, out, status, detail)
    real(c_float), intent(in) :: mean_anomaly; real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_true_from_parabolic_mean_f32(mean_anomaly, out, detail)
  end subroutine orbit_true_from_parabolic_mean_f32
  subroutine orbit_parabolic_mean_from_true_f64(true_anomaly, out, status, detail)
    real(c_double), intent(in) :: true_anomaly; real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_parabolic_mean_from_true(true_anomaly, out, detail)
  end subroutine orbit_parabolic_mean_from_true_f64
  subroutine orbit_parabolic_mean_from_true_f32(true_anomaly, out, status, detail)
    real(c_float), intent(in) :: true_anomaly; real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_parabolic_mean_from_true_f32(true_anomaly, out, detail)
  end subroutine orbit_parabolic_mean_from_true_f32
  subroutine orbit_true_from_mean_f64(mean_anomaly, e, out, status, detail)
    real(c_double), intent(in) :: mean_anomaly; real(c_double), intent(in) :: e; real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_true_from_mean(mean_anomaly, e, out, detail)
  end subroutine orbit_true_from_mean_f64
  subroutine orbit_true_from_mean_f32(mean_anomaly, e, out, status, detail)
    real(c_float), intent(in) :: mean_anomaly; real(c_float), intent(in) :: e; real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_true_from_mean_f32(mean_anomaly, e, out, detail)
  end subroutine orbit_true_from_mean_f32
  subroutine orbit_stumpff_c2_f64(psi, out, status, detail)
    real(c_double), intent(in) :: psi; real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_stumpff_c2(psi, out, detail)
  end subroutine orbit_stumpff_c2_f64
  subroutine orbit_stumpff_c2_f32(psi, out, status, detail)
    real(c_float), intent(in) :: psi; real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_stumpff_c2_f32(psi, out, detail)
  end subroutine orbit_stumpff_c2_f32
  subroutine orbit_stumpff_c3_f64(psi, out, status, detail)
    real(c_double), intent(in) :: psi; real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_stumpff_c3(psi, out, detail)
  end subroutine orbit_stumpff_c3_f64
  subroutine orbit_stumpff_c3_f32(psi, out, status, detail)
    real(c_float), intent(in) :: psi; real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_stumpff_c3_f32(psi, out, detail)
  end subroutine orbit_stumpff_c3_f32
  subroutine orbit_classical_to_state_f64(elements, mu, out, status, detail)
    type(orbit_classical), intent(in) :: elements; real(c_double), intent(in) :: mu; type(orbit_state), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_classical_to_state(elements, mu, out, detail)
  end subroutine orbit_classical_to_state_f64
  subroutine orbit_classical_to_state_f32(elements, mu, out, status, detail)
    type(orbit_classical_f32), intent(in) :: elements; real(c_float), intent(in) :: mu
    type(orbit_state_f32), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_classical_to_state_f32(elements, mu, out, detail)
  end subroutine orbit_classical_to_state_f32
  subroutine orbit_state_to_classical_f64(state, mu, out, status, detail)
    type(orbit_state), intent(in) :: state; real(c_double), intent(in) :: mu; type(orbit_classical), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_state_to_classical(state, mu, out, detail)
  end subroutine orbit_state_to_classical_f64
  subroutine orbit_state_to_classical_f32(state, mu, out, status, detail)
    type(orbit_state_f32), intent(in) :: state; real(c_float), intent(in) :: mu; type(orbit_classical_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_state_to_classical_f32(state, mu, out, detail)
  end subroutine orbit_state_to_classical_f32
  subroutine orbit_equinoctial_to_state_f64(elements, mu, out, status, detail)
    type(orbit_equinoctial), intent(in) :: elements; real(c_double), intent(in) :: mu; type(orbit_state), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_equinoctial_to_state(elements, mu, out, detail)
  end subroutine orbit_equinoctial_to_state_f64
  subroutine orbit_equinoctial_to_state_f32(elements, mu, out, status, detail)
    type(orbit_equinoctial_f32), intent(in) :: elements; real(c_float), intent(in) :: mu
    type(orbit_state_f32), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_equinoctial_to_state_f32(elements, mu, out, detail)
  end subroutine orbit_equinoctial_to_state_f32
  subroutine orbit_state_to_equinoctial_f64(state, mu, out, status, detail)
    type(orbit_state), intent(in) :: state; real(c_double), intent(in) :: mu; type(orbit_equinoctial), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_state_to_equinoctial(state, mu, out, detail)
  end subroutine orbit_state_to_equinoctial_f64
  subroutine orbit_state_to_equinoctial_f32(state, mu, out, status, detail)
    type(orbit_state_f32), intent(in) :: state; real(c_float), intent(in) :: mu; type(orbit_equinoctial_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_state_to_equinoctial_f32(state, mu, out, detail)
  end subroutine orbit_state_to_equinoctial_f32
  subroutine orbit_classical_to_equinoctial_f64(elements, out, status, detail)
    type(orbit_classical), intent(in) :: elements; type(orbit_equinoctial), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_classical_to_equinoctial(elements, out, detail)
  end subroutine orbit_classical_to_equinoctial_f64
  subroutine orbit_classical_to_equinoctial_f32(elements, out, status, detail)
    type(orbit_classical_f32), intent(in) :: elements; type(orbit_equinoctial_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_classical_to_equinoctial_f32(elements, out, detail)
  end subroutine orbit_classical_to_equinoctial_f32
  subroutine orbit_equinoctial_to_classical_f64(elements, out, status, detail)
    type(orbit_equinoctial), intent(in) :: elements; type(orbit_classical), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_equinoctial_to_classical(elements, out, detail)
  end subroutine orbit_equinoctial_to_classical_f64
  subroutine orbit_equinoctial_to_classical_f32(elements, out, status, detail)
    type(orbit_equinoctial_f32), intent(in) :: elements; type(orbit_classical_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_equinoctial_to_classical_f32(elements, out, detail)
  end subroutine orbit_equinoctial_to_classical_f32
  subroutine orbit_propagate_f64(state, dt, mu, out, status, detail)
    type(orbit_state), intent(in) :: state; real(c_double), intent(in) :: dt; real(c_double), intent(in) :: mu
    type(orbit_state), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_propagate(state, dt, mu, out, detail)
  end subroutine orbit_propagate_f64
  subroutine orbit_propagate_f32(state, dt, mu, out, status, detail)
    type(orbit_state_f32), intent(in) :: state; real(c_float), intent(in) :: dt; real(c_float), intent(in) :: mu
    type(orbit_state_f32), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_propagate_f32(state, dt, mu, out, detail)
  end subroutine orbit_propagate_f32
  subroutine orbit_j2_rates_f64(a, e, i, mu, j2, r_eq, out, status, detail)
    real(c_double), intent(in) :: a; real(c_double), intent(in) :: e; real(c_double), intent(in) :: i
    real(c_double), intent(in) :: mu; real(c_double), intent(in) :: j2; real(c_double), intent(in) :: r_eq
    type(orbit_j2_rates_result), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_j2_rates(a, e, i, mu, j2, r_eq, out, detail)
  end subroutine orbit_j2_rates_f64
  subroutine orbit_j2_rates_f32(a, e, i, mu, j2, r_eq, out, status, detail)
    real(c_float), intent(in) :: a; real(c_float), intent(in) :: e; real(c_float), intent(in) :: i
    real(c_float), intent(in) :: mu; real(c_float), intent(in) :: j2; real(c_float), intent(in) :: r_eq
    type(orbit_j2_rates_result_f32), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_j2_rates_f32(a, e, i, mu, j2, r_eq, out, detail)
  end subroutine orbit_j2_rates_f32
  subroutine orbit_hohmann_f64(r1, r2, mu, out, status, detail)
    real(c_double), intent(in) :: r1; real(c_double), intent(in) :: r2; real(c_double), intent(in) :: mu
    type(orbit_hohmann_result), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_hohmann(r1, r2, mu, out, detail)
  end subroutine orbit_hohmann_f64
  subroutine orbit_hohmann_f32(r1, r2, mu, out, status, detail)
    real(c_float), intent(in) :: r1; real(c_float), intent(in) :: r2; real(c_float), intent(in) :: mu
    type(orbit_hohmann_result_f32), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_hohmann_f32(r1, r2, mu, out, detail)
  end subroutine orbit_hohmann_f32
  subroutine orbit_bielliptic_f64(r1, rb, r2, mu, out, status, detail)
    real(c_double), intent(in) :: r1; real(c_double), intent(in) :: rb; real(c_double), intent(in) :: r2
    real(c_double), intent(in) :: mu; type(orbit_bielliptic_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_bielliptic(r1, rb, r2, mu, out, detail)
  end subroutine orbit_bielliptic_f64
  subroutine orbit_bielliptic_f32(r1, rb, r2, mu, out, status, detail)
    real(c_float), intent(in) :: r1; real(c_float), intent(in) :: rb; real(c_float), intent(in) :: r2
    real(c_float), intent(in) :: mu; type(orbit_bielliptic_result_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_bielliptic_f32(r1, rb, r2, mu, out, detail)
  end subroutine orbit_bielliptic_f32
  subroutine orbit_plane_change_f64(v, angle, out, status, detail)
    real(c_double), intent(in) :: v; real(c_double), intent(in) :: angle; real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_plane_change(v, angle, out, detail)
  end subroutine orbit_plane_change_f64
  subroutine orbit_plane_change_f32(v, angle, out, status, detail)
    real(c_float), intent(in) :: v; real(c_float), intent(in) :: angle; real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_plane_change_f32(v, angle, out, detail)
  end subroutine orbit_plane_change_f32
  subroutine orbit_combined_plane_change_f64(v1, v2, angle, out, status, detail)
    real(c_double), intent(in) :: v1; real(c_double), intent(in) :: v2; real(c_double), intent(in) :: angle
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_combined_plane_change(v1, v2, angle, out, detail)
  end subroutine orbit_combined_plane_change_f64
  subroutine orbit_combined_plane_change_f32(v1, v2, angle, out, status, detail)
    real(c_float), intent(in) :: v1; real(c_float), intent(in) :: v2; real(c_float), intent(in) :: angle
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_combined_plane_change_f32(v1, v2, angle, out, detail)
  end subroutine orbit_combined_plane_change_f32
  subroutine orbit_universal_anomaly_f64(r0, rv0, alpha, dt, mu, out, status, detail)
    real(c_double), intent(in) :: r0; real(c_double), intent(in) :: rv0; real(c_double), intent(in) :: alpha
    real(c_double), intent(in) :: dt; real(c_double), intent(in) :: mu; real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_universal_anomaly(r0, rv0, alpha, dt, mu, out, detail)
  end subroutine orbit_universal_anomaly_f64
  subroutine orbit_universal_anomaly_f32(r0, rv0, alpha, dt, mu, out, status, detail)
    real(c_float), intent(in) :: r0; real(c_float), intent(in) :: rv0; real(c_float), intent(in) :: alpha
    real(c_float), intent(in) :: dt; real(c_float), intent(in) :: mu; real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_universal_anomaly_f32(r0, rv0, alpha, dt, mu, out, detail)
  end subroutine orbit_universal_anomaly_f32
  subroutine orbit_sun_synchronous_inclination_f64(a, e, raan_dot, mu, j2, r_eq, out, status, &
      & detail)
    real(c_double), intent(in) :: a; real(c_double), intent(in) :: e; real(c_double), intent(in) :: raan_dot
    real(c_double), intent(in) :: mu; real(c_double), intent(in) :: j2; real(c_double), intent(in) :: r_eq
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_sun_synchronous_inclination(a, e, raan_dot, mu, j2, r_eq, out, detail)
  end subroutine orbit_sun_synchronous_inclination_f64
  subroutine orbit_sun_synchronous_inclination_f32(a, e, raan_dot, mu, j2, r_eq, out, status, &
      & detail)
    real(c_float), intent(in) :: a; real(c_float), intent(in) :: e; real(c_float), intent(in) :: raan_dot
    real(c_float), intent(in) :: mu; real(c_float), intent(in) :: j2; real(c_float), intent(in) :: r_eq
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_sun_synchronous_inclination_f32(a, e, raan_dot, mu, j2, r_eq, out, detail)
  end subroutine orbit_sun_synchronous_inclination_f32
  subroutine orbit_lambert_f64(r1, r2, tof, mu, direction, out, status, detail)
    real(c_double), intent(in) :: r1(3); real(c_double), intent(in) :: r2(3); real(c_double), intent(in) :: tof
    real(c_double), intent(in) :: mu; integer(c_int32_t), intent(in) :: direction
    type(orbit_lambert_result), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_lambert(r1, r2, tof, mu, direction, out, detail)
  end subroutine orbit_lambert_f64
  subroutine orbit_lambert_f32(r1, r2, tof, mu, direction, out, status, detail)
    real(c_float), intent(in) :: r1(3); real(c_float), intent(in) :: r2(3); real(c_float), intent(in) :: tof
    real(c_float), intent(in) :: mu; integer(c_int32_t), intent(in) :: direction
    type(orbit_lambert_result_f32), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_lambert_f32(r1, r2, tof, mu, direction, out, detail)
  end subroutine orbit_lambert_f32
  subroutine orbit_nodal_period_f64(a, e, i, mu, j2, r_eq, out, status, detail)
    real(c_double), intent(in) :: a; real(c_double), intent(in) :: e; real(c_double), intent(in) :: i
    real(c_double), intent(in) :: mu; real(c_double), intent(in) :: j2; real(c_double), intent(in) :: r_eq
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_nodal_period(a, e, i, mu, j2, r_eq, out, detail)
  end subroutine orbit_nodal_period_f64
  subroutine orbit_nodal_period_f32(a, e, i, mu, j2, r_eq, out, status, detail)
    real(c_float), intent(in) :: a; real(c_float), intent(in) :: e; real(c_float), intent(in) :: i
    real(c_float), intent(in) :: mu; real(c_float), intent(in) :: j2; real(c_float), intent(in) :: r_eq
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_nodal_period_f32(a, e, i, mu, j2, r_eq, out, detail)
  end subroutine orbit_nodal_period_f32
  subroutine orbit_apsidal_period_f64(a, e, i, mu, j2, r_eq, out, status, detail)
    real(c_double), intent(in) :: a; real(c_double), intent(in) :: e; real(c_double), intent(in) :: i
    real(c_double), intent(in) :: mu; real(c_double), intent(in) :: j2; real(c_double), intent(in) :: r_eq
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_apsidal_period(a, e, i, mu, j2, r_eq, out, detail)
  end subroutine orbit_apsidal_period_f64
  subroutine orbit_apsidal_period_f32(a, e, i, mu, j2, r_eq, out, status, detail)
    real(c_float), intent(in) :: a; real(c_float), intent(in) :: e; real(c_float), intent(in) :: i
    real(c_float), intent(in) :: mu; real(c_float), intent(in) :: j2; real(c_float), intent(in) :: r_eq
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_apsidal_period_f32(a, e, i, mu, j2, r_eq, out, detail)
  end subroutine orbit_apsidal_period_f32
  subroutine orbit_sun_synchronous_semi_major_axis_f64(e, i, raan_dot, mu, j2, r_eq, out, &
      & status, detail)
    real(c_double), intent(in) :: e; real(c_double), intent(in) :: i; real(c_double), intent(in) :: raan_dot
    real(c_double), intent(in) :: mu; real(c_double), intent(in) :: j2; real(c_double), intent(in) :: r_eq
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_sun_synchronous_semi_major_axis(e, i, raan_dot, mu, j2, r_eq, out, detail)
  end subroutine orbit_sun_synchronous_semi_major_axis_f64
  subroutine orbit_sun_synchronous_semi_major_axis_f32(e, i, raan_dot, mu, j2, r_eq, out, &
      & status, detail)
    real(c_float), intent(in) :: e; real(c_float), intent(in) :: i; real(c_float), intent(in) :: raan_dot
    real(c_float), intent(in) :: mu; real(c_float), intent(in) :: j2; real(c_float), intent(in) :: r_eq
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_sun_synchronous_semi_major_axis_f32(e, i, raan_dot, mu, j2, r_eq, out, detail)
  end subroutine orbit_sun_synchronous_semi_major_axis_f32
  subroutine orbit_time_of_flight_f64(p, e, nu1, nu2, mu, out, status, detail)
    real(c_double), intent(in) :: p; real(c_double), intent(in) :: e; real(c_double), intent(in) :: nu1
    real(c_double), intent(in) :: nu2; real(c_double), intent(in) :: mu; real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_time_of_flight(p, e, nu1, nu2, mu, out, detail)
  end subroutine orbit_time_of_flight_f64
  subroutine orbit_time_of_flight_f32(p, e, nu1, nu2, mu, out, status, detail)
    real(c_float), intent(in) :: p; real(c_float), intent(in) :: e; real(c_float), intent(in) :: nu1
    real(c_float), intent(in) :: nu2; real(c_float), intent(in) :: mu; real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_time_of_flight_f32(p, e, nu1, nu2, mu, out, detail)
  end subroutine orbit_time_of_flight_f32
  subroutine orbit_true_at_time_f64(p, e, nu0, dt, mu, out, status, detail)
    real(c_double), intent(in) :: p; real(c_double), intent(in) :: e; real(c_double), intent(in) :: nu0
    real(c_double), intent(in) :: dt; real(c_double), intent(in) :: mu; real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_true_at_time(p, e, nu0, dt, mu, out, detail)
  end subroutine orbit_true_at_time_f64
  subroutine orbit_true_at_time_f32(p, e, nu0, dt, mu, out, status, detail)
    real(c_float), intent(in) :: p; real(c_float), intent(in) :: e; real(c_float), intent(in) :: nu0
    real(c_float), intent(in) :: dt; real(c_float), intent(in) :: mu; real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_true_at_time_f32(p, e, nu0, dt, mu, out, detail)
  end subroutine orbit_true_at_time_f32
  subroutine orbit_departure_delta_v_f64(r, v_inf, mu, out, status, detail)
    real(c_double), intent(in) :: r; real(c_double), intent(in) :: v_inf; real(c_double), intent(in) :: mu
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_departure_delta_v(r, v_inf, mu, out, detail)
  end subroutine orbit_departure_delta_v_f64
  subroutine orbit_departure_delta_v_f32(r, v_inf, mu, out, status, detail)
    real(c_float), intent(in) :: r; real(c_float), intent(in) :: v_inf; real(c_float), intent(in) :: mu
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_departure_delta_v_f32(r, v_inf, mu, out, detail)
  end subroutine orbit_departure_delta_v_f32
  subroutine orbit_rendezvous_phase_angle_f64(r1, r2, mu, out, status, detail)
    real(c_double), intent(in) :: r1; real(c_double), intent(in) :: r2; real(c_double), intent(in) :: mu
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_rendezvous_phase_angle(r1, r2, mu, out, detail)
  end subroutine orbit_rendezvous_phase_angle_f64
  subroutine orbit_rendezvous_phase_angle_f32(r1, r2, mu, out, status, detail)
    real(c_float), intent(in) :: r1; real(c_float), intent(in) :: r2; real(c_float), intent(in) :: mu
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_rendezvous_phase_angle_f32(r1, r2, mu, out, detail)
  end subroutine orbit_rendezvous_phase_angle_f32
  subroutine orbit_phasing_f64(r, phase, revs, mu, out, status, detail)
    real(c_double), intent(in) :: r; real(c_double), intent(in) :: phase; integer(c_int32_t), intent(in) :: revs
    real(c_double), intent(in) :: mu; type(orbit_hohmann_result), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_phasing(r, phase, revs, mu, out, detail)
  end subroutine orbit_phasing_f64
  subroutine orbit_phasing_f32(r, phase, revs, mu, out, status, detail)
    real(c_float), intent(in) :: r; real(c_float), intent(in) :: phase; integer(c_int32_t), intent(in) :: revs
    real(c_float), intent(in) :: mu; type(orbit_hohmann_result_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_phasing_f32(r, phase, revs, mu, out, detail)
  end subroutine orbit_phasing_f32
  subroutine orbit_cw_state_transition_f64(n, t, out, status, detail)
    real(c_double), intent(in) :: n
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: out(36); integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cw_state_transition(n, t, out, detail)
  end subroutine orbit_cw_state_transition_f64
  subroutine orbit_cw_state_transition_f32(n, t, out, status, detail)
    real(c_float), intent(in) :: n
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: out(36); integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cw_state_transition_f32(n, t, out, detail)
  end subroutine orbit_cw_state_transition_f32
  subroutine orbit_cw_propagate_f64(state, n, t, out, status, detail)
    type(orbit_state), intent(in) :: state
    real(c_double), intent(in) :: n
    real(c_double), intent(in) :: t
    type(orbit_state), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cw_propagate(state, n, t, out, detail)
  end subroutine orbit_cw_propagate_f64
  subroutine orbit_cw_propagate_f32(state, n, t, out, status, detail)
    type(orbit_state_f32), intent(in) :: state
    real(c_float), intent(in) :: n
    real(c_float), intent(in) :: t
    type(orbit_state_f32), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cw_propagate_f32(state, n, t, out, detail)
  end subroutine orbit_cw_propagate_f32
  subroutine orbit_cw_two_impulse_f64(state, n, tof, out, status, detail)
    type(orbit_state), intent(in) :: state
    real(c_double), intent(in) :: n
    real(c_double), intent(in) :: tof
    type(orbit_lambert_result), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cw_two_impulse(state, n, tof, out, detail)
  end subroutine orbit_cw_two_impulse_f64
  subroutine orbit_cw_two_impulse_f32(state, n, tof, out, status, detail)
    type(orbit_state_f32), intent(in) :: state
    real(c_float), intent(in) :: n
    real(c_float), intent(in) :: tof
    type(orbit_lambert_result_f32), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cw_two_impulse_f32(state, n, tof, out, detail)
  end subroutine orbit_cw_two_impulse_f32
  subroutine orbit_hill_drift_per_orbit_f64(da, out, status, detail)
    real(c_double), intent(in) :: da
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_hill_drift_per_orbit(da, out, detail)
  end subroutine orbit_hill_drift_per_orbit_f64
  subroutine orbit_hill_drift_per_orbit_f32(da, out, status, detail)
    real(c_float), intent(in) :: da
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_hill_drift_per_orbit_f32(da, out, detail)
  end subroutine orbit_hill_drift_per_orbit_f32
  subroutine orbit_hill_drift_rate_f64(n, da, out, status, detail)
    real(c_double), intent(in) :: n
    real(c_double), intent(in) :: da
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_hill_drift_rate(n, da, out, detail)
  end subroutine orbit_hill_drift_rate_f64
  subroutine orbit_hill_drift_rate_f32(n, da, out, status, detail)
    real(c_float), intent(in) :: n
    real(c_float), intent(in) :: da
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_hill_drift_rate_f32(n, da, out, detail)
  end subroutine orbit_hill_drift_rate_f32
  subroutine orbit_edelbaum_delta_v_f64(v0, vf, di, out, status, detail)
    real(c_double), intent(in) :: v0
    real(c_double), intent(in) :: vf
    real(c_double), intent(in) :: di
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_edelbaum_delta_v(v0, vf, di, out, detail)
  end subroutine orbit_edelbaum_delta_v_f64
  subroutine orbit_edelbaum_delta_v_f32(v0, vf, di, out, status, detail)
    real(c_float), intent(in) :: v0
    real(c_float), intent(in) :: vf
    real(c_float), intent(in) :: di
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_edelbaum_delta_v_f32(v0, vf, di, out, detail)
  end subroutine orbit_edelbaum_delta_v_f32
  subroutine orbit_edelbaum_start_yaw_f64(v0, vf, di, out, status, detail)
    real(c_double), intent(in) :: v0
    real(c_double), intent(in) :: vf
    real(c_double), intent(in) :: di
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_edelbaum_start_yaw(v0, vf, di, out, detail)
  end subroutine orbit_edelbaum_start_yaw_f64
  subroutine orbit_edelbaum_start_yaw_f32(v0, vf, di, out, status, detail)
    real(c_float), intent(in) :: v0
    real(c_float), intent(in) :: vf
    real(c_float), intent(in) :: di
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_edelbaum_start_yaw_f32(v0, vf, di, out, detail)
  end subroutine orbit_edelbaum_start_yaw_f32
  subroutine orbit_constant_acceleration_time_f64(dv, a, out, status, detail)
    real(c_double), intent(in) :: dv
    real(c_double), intent(in) :: a
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_constant_acceleration_time(dv, a, out, detail)
  end subroutine orbit_constant_acceleration_time_f64
  subroutine orbit_constant_acceleration_time_f32(dv, a, out, status, detail)
    real(c_float), intent(in) :: dv
    real(c_float), intent(in) :: a
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_constant_acceleration_time_f32(dv, a, out, detail)
  end subroutine orbit_constant_acceleration_time_f32
  subroutine orbit_oberth_excess_speed_f64(v_inf, dv, rp, mu, out, status, detail)
    real(c_double), intent(in) :: v_inf
    real(c_double), intent(in) :: dv
    real(c_double), intent(in) :: rp
    real(c_double), intent(in) :: mu
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_oberth_excess_speed(v_inf, dv, rp, mu, out, detail)
  end subroutine orbit_oberth_excess_speed_f64
  subroutine orbit_oberth_excess_speed_f32(v_inf, dv, rp, mu, out, status, detail)
    real(c_float), intent(in) :: v_inf
    real(c_float), intent(in) :: dv
    real(c_float), intent(in) :: rp
    real(c_float), intent(in) :: mu
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_oberth_excess_speed_f32(v_inf, dv, rp, mu, out, detail)
  end subroutine orbit_oberth_excess_speed_f32
  subroutine orbit_ground_track_shift_f64(period, omega, out, status, detail)
    real(c_double), intent(in) :: period
    real(c_double), intent(in) :: omega
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_ground_track_shift(period, omega, out, detail)
  end subroutine orbit_ground_track_shift_f64
  subroutine orbit_ground_track_shift_f32(period, omega, out, status, detail)
    real(c_float), intent(in) :: period
    real(c_float), intent(in) :: omega
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_ground_track_shift_f32(period, omega, out, detail)
  end subroutine orbit_ground_track_shift_f32
  subroutine orbit_repeat_ground_track_semi_major_axis_f64(revs, days, omega, mu, out, status, detail)
    integer(c_int32_t), intent(in) :: revs
    integer(c_int32_t), intent(in) :: days
    real(c_double), intent(in) :: omega
    real(c_double), intent(in) :: mu
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_repeat_ground_track_semi_major_axis(revs, days, omega, mu, out, detail)
  end subroutine orbit_repeat_ground_track_semi_major_axis_f64
  subroutine orbit_repeat_ground_track_semi_major_axis_f32(revs, days, omega, mu, out, status, detail)
    integer(c_int32_t), intent(in) :: revs
    integer(c_int32_t), intent(in) :: days
    real(c_float), intent(in) :: omega
    real(c_float), intent(in) :: mu
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_repeat_ground_track_semi_major_axis_f32(revs, days, omega, mu, out, detail)
  end subroutine orbit_repeat_ground_track_semi_major_axis_f32
  subroutine orbit_flight_path_angle_f64(e, nu, out, status, detail)
    real(c_double), intent(in) :: e; real(c_double), intent(in) :: nu; real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_flight_path_angle(e, nu, out, detail)
  end subroutine orbit_flight_path_angle_f64
  subroutine orbit_flight_path_angle_f32(e, nu, out, status, detail)
    real(c_float), intent(in) :: e; real(c_float), intent(in) :: nu; real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_flight_path_angle_f32(e, nu, out, detail)
  end subroutine orbit_flight_path_angle_f32
  subroutine orbit_radius_at_true_f64(p, e, nu, out, status, detail)
    real(c_double), intent(in) :: p; real(c_double), intent(in) :: e; real(c_double), intent(in) :: nu
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_radius_at_true(p, e, nu, out, detail)
  end subroutine orbit_radius_at_true_f64
  subroutine orbit_radius_at_true_f32(p, e, nu, out, status, detail)
    real(c_float), intent(in) :: p; real(c_float), intent(in) :: e; real(c_float), intent(in) :: nu
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_radius_at_true_f32(p, e, nu, out, detail)
  end subroutine orbit_radius_at_true_f32
  subroutine orbit_speed_at_true_f64(p, e, nu, mu, out, status, detail)
    real(c_double), intent(in) :: p; real(c_double), intent(in) :: e; real(c_double), intent(in) :: nu
    real(c_double), intent(in) :: mu; real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_speed_at_true(p, e, nu, mu, out, detail)
  end subroutine orbit_speed_at_true_f64
  subroutine orbit_speed_at_true_f32(p, e, nu, mu, out, status, detail)
    real(c_float), intent(in) :: p; real(c_float), intent(in) :: e; real(c_float), intent(in) :: nu
    real(c_float), intent(in) :: mu; real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_speed_at_true_f32(p, e, nu, mu, out, detail)
  end subroutine orbit_speed_at_true_f32
  subroutine orbit_true_at_radius_f64(p, e, r, out, status, detail)
    real(c_double), intent(in) :: p; real(c_double), intent(in) :: e; real(c_double), intent(in) :: r
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_true_at_radius(p, e, r, out, detail)
  end subroutine orbit_true_at_radius_f64
  subroutine orbit_true_at_radius_f32(p, e, r, out, status, detail)
    real(c_float), intent(in) :: p; real(c_float), intent(in) :: e; real(c_float), intent(in) :: r
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_true_at_radius_f32(p, e, r, out, detail)
  end subroutine orbit_true_at_radius_f32
  subroutine orbit_mean_longitude_from_true_f64(f, g, true_longitude, out, status, detail)
    real(c_double), intent(in) :: f; real(c_double), intent(in) :: g; real(c_double), intent(in) :: true_longitude
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_mean_longitude_from_true(f, g, true_longitude, out, detail)
  end subroutine orbit_mean_longitude_from_true_f64
  subroutine orbit_mean_longitude_from_true_f32(f, g, true_longitude, out, status, detail)
    real(c_float), intent(in) :: f; real(c_float), intent(in) :: g; real(c_float), intent(in) :: true_longitude
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_mean_longitude_from_true_f32(f, g, true_longitude, out, detail)
  end subroutine orbit_mean_longitude_from_true_f32
  subroutine orbit_eccentric_longitude_from_mean_f64(f, g, mean_longitude, out, status, detail)
    real(c_double), intent(in) :: f; real(c_double), intent(in) :: g; real(c_double), intent(in) :: mean_longitude
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_eccentric_longitude_from_mean(f, g, mean_longitude, out, detail)
  end subroutine orbit_eccentric_longitude_from_mean_f64
  subroutine orbit_eccentric_longitude_from_mean_f32(f, g, mean_longitude, out, status, detail)
    real(c_float), intent(in) :: f; real(c_float), intent(in) :: g; real(c_float), intent(in) :: mean_longitude
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_eccentric_longitude_from_mean_f32(f, g, mean_longitude, out, detail)
  end subroutine orbit_eccentric_longitude_from_mean_f32
  subroutine orbit_true_longitude_from_mean_f64(f, g, mean_longitude, out, status, detail)
    real(c_double), intent(in) :: f; real(c_double), intent(in) :: g; real(c_double), intent(in) :: mean_longitude
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_true_longitude_from_mean(f, g, mean_longitude, out, detail)
  end subroutine orbit_true_longitude_from_mean_f64
  subroutine orbit_true_longitude_from_mean_f32(f, g, mean_longitude, out, status, detail)
    real(c_float), intent(in) :: f; real(c_float), intent(in) :: g; real(c_float), intent(in) :: mean_longitude
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_true_longitude_from_mean_f32(f, g, mean_longitude, out, detail)
  end subroutine orbit_true_longitude_from_mean_f32
  subroutine orbit_propagate_j2_secular_f64(elements, dt, mu, j2, r_eq, out, status, detail)
    type(orbit_classical), intent(in) :: elements; real(c_double), intent(in) :: dt; real(c_double), intent(in) :: mu
    real(c_double), intent(in) :: j2; real(c_double), intent(in) :: r_eq; type(orbit_classical), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_propagate_j2_secular(elements, dt, mu, j2, r_eq, out, detail)
  end subroutine orbit_propagate_j2_secular_f64
  subroutine orbit_propagate_j2_secular_f32(elements, dt, mu, j2, r_eq, out, status, detail)
    type(orbit_classical_f32), intent(in) :: elements; real(c_float), intent(in) :: dt; real(c_float), intent(in) :: mu
    real(c_float), intent(in) :: j2; real(c_float), intent(in) :: r_eq; type(orbit_classical_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_propagate_j2_secular_f32(elements, dt, mu, j2, r_eq, out, detail)
  end subroutine orbit_propagate_j2_secular_f32
  subroutine orbit_add_f64(a, b, out, status, detail)
    real(c_double), intent(in) :: a(3); real(c_double), intent(in) :: b(3); type(orbit_vector), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_add(a, b, out, detail)
  end subroutine orbit_add_f64
  subroutine orbit_add_f32(a, b, out, status, detail)
    real(c_float), intent(in) :: a(3); real(c_float), intent(in) :: b(3); type(orbit_vector_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_add_f32(a, b, out, detail)
  end subroutine orbit_add_f32
  subroutine orbit_sub_f64(a, b, out, status, detail)
    real(c_double), intent(in) :: a(3); real(c_double), intent(in) :: b(3); type(orbit_vector), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_sub(a, b, out, detail)
  end subroutine orbit_sub_f64
  subroutine orbit_sub_f32(a, b, out, status, detail)
    real(c_float), intent(in) :: a(3); real(c_float), intent(in) :: b(3); type(orbit_vector_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_sub_f32(a, b, out, detail)
  end subroutine orbit_sub_f32
  subroutine orbit_scale_f64(s, a, out, status, detail)
    real(c_double), intent(in) :: s; real(c_double), intent(in) :: a(3); type(orbit_vector), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_scale(s, a, out, detail)
  end subroutine orbit_scale_f64
  subroutine orbit_scale_f32(s, a, out, status, detail)
    real(c_float), intent(in) :: s; real(c_float), intent(in) :: a(3); type(orbit_vector_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_scale_f32(s, a, out, detail)
  end subroutine orbit_scale_f32
  subroutine orbit_dot_f64(a, b, out, status, detail)
    real(c_double), intent(in) :: a(3); real(c_double), intent(in) :: b(3); real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_dot(a, b, out, detail)
  end subroutine orbit_dot_f64
  subroutine orbit_dot_f32(a, b, out, status, detail)
    real(c_float), intent(in) :: a(3); real(c_float), intent(in) :: b(3); real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_dot_f32(a, b, out, detail)
  end subroutine orbit_dot_f32
  subroutine orbit_cross_f64(a, b, out, status, detail)
    real(c_double), intent(in) :: a(3); real(c_double), intent(in) :: b(3); type(orbit_vector), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_cross(a, b, out, detail)
  end subroutine orbit_cross_f64
  subroutine orbit_cross_f32(a, b, out, status, detail)
    real(c_float), intent(in) :: a(3); real(c_float), intent(in) :: b(3); type(orbit_vector_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_cross_f32(a, b, out, detail)
  end subroutine orbit_cross_f32
  subroutine orbit_norm_f64(a, out, status, detail)
    real(c_double), intent(in) :: a(3); real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_norm(a, out, detail)
  end subroutine orbit_norm_f64
  subroutine orbit_norm_f32(a, out, status, detail)
    real(c_float), intent(in) :: a(3); real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_norm_f32(a, out, detail)
  end subroutine orbit_norm_f32
  subroutine orbit_classical_to_delaunay_f64(elements, mu, out, status, detail)
    type(orbit_classical), intent(in) :: elements; real(c_double), intent(in) :: mu; type(orbit_delaunay), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_classical_to_delaunay(elements, mu, out, detail)
  end subroutine orbit_classical_to_delaunay_f64
  subroutine orbit_classical_to_delaunay_f32(elements, mu, out, status, detail)
    type(orbit_classical_f32), intent(in) :: elements; real(c_float), intent(in) :: mu
    type(orbit_delaunay_f32), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_classical_to_delaunay_f32(elements, mu, out, detail)
  end subroutine orbit_classical_to_delaunay_f32
  subroutine orbit_delaunay_to_classical_f64(d, mu, out, status, detail)
    type(orbit_delaunay), intent(in) :: d; real(c_double), intent(in) :: mu; type(orbit_classical), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_delaunay_to_classical(d, mu, out, detail)
  end subroutine orbit_delaunay_to_classical_f64
  subroutine orbit_delaunay_to_classical_f32(d, mu, out, status, detail)
    type(orbit_delaunay_f32), intent(in) :: d; real(c_float), intent(in) :: mu; type(orbit_classical_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_delaunay_to_classical_f32(d, mu, out, detail)
  end subroutine orbit_delaunay_to_classical_f32
  subroutine orbit_lambert_multi_f64(r1, r2, tof, mu, direction, revs, right_branch, out, &
      & status, detail)
    real(c_double), intent(in) :: r1(3); real(c_double), intent(in) :: r2(3); real(c_double), intent(in) :: tof
    real(c_double), intent(in) :: mu; integer(c_int32_t), intent(in) :: direction; integer(c_int32_t), intent(in) :: revs
    integer(c_int32_t), intent(in) :: right_branch; type(orbit_lambert_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_lambert_multi(r1, r2, tof, mu, direction, revs, right_branch, out, detail)
  end subroutine orbit_lambert_multi_f64
  subroutine orbit_lambert_multi_f32(r1, r2, tof, mu, direction, revs, right_branch, out, &
      & status, detail)
    real(c_float), intent(in) :: r1(3); real(c_float), intent(in) :: r2(3); real(c_float), intent(in) :: tof
    real(c_float), intent(in) :: mu; integer(c_int32_t), intent(in) :: direction; integer(c_int32_t), intent(in) :: revs
    integer(c_int32_t), intent(in) :: right_branch; type(orbit_lambert_result_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_lambert_multi_f32(r1, r2, tof, mu, direction, revs, right_branch, out, detail)
  end subroutine orbit_lambert_multi_f32
  subroutine orbit_lambert_izzo_f64(r1, r2, tof, mu, direction, out, status, detail)
    real(c_double), intent(in) :: r1(3); real(c_double), intent(in) :: r2(3); real(c_double), intent(in) :: tof
    real(c_double), intent(in) :: mu; integer(c_int32_t), intent(in) :: direction
    type(orbit_lambert_result), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_lambert_izzo(r1, r2, tof, mu, direction, out, detail)
  end subroutine orbit_lambert_izzo_f64
  subroutine orbit_lambert_izzo_f32(r1, r2, tof, mu, direction, out, status, detail)
    real(c_float), intent(in) :: r1(3); real(c_float), intent(in) :: r2(3); real(c_float), intent(in) :: tof
    real(c_float), intent(in) :: mu; integer(c_int32_t), intent(in) :: direction
    type(orbit_lambert_result_f32), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_lambert_izzo_f32(r1, r2, tof, mu, direction, out, detail)
  end subroutine orbit_lambert_izzo_f32
  subroutine orbit_lambert_izzo_multi_f64(r1, r2, tof, mu, direction, revs, right_branch, out, &
      & status, detail)
    real(c_double), intent(in) :: r1(3); real(c_double), intent(in) :: r2(3); real(c_double), intent(in) :: tof
    real(c_double), intent(in) :: mu; integer(c_int32_t), intent(in) :: direction; integer(c_int32_t), intent(in) :: revs
    integer(c_int32_t), intent(in) :: right_branch; type(orbit_lambert_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_lambert_izzo_multi(r1, r2, tof, mu, direction, revs, right_branch, out, detail)
  end subroutine orbit_lambert_izzo_multi_f64
  subroutine orbit_lambert_izzo_multi_f32(r1, r2, tof, mu, direction, revs, right_branch, out, &
      & status, detail)
    real(c_float), intent(in) :: r1(3); real(c_float), intent(in) :: r2(3); real(c_float), intent(in) :: tof
    real(c_float), intent(in) :: mu; integer(c_int32_t), intent(in) :: direction; integer(c_int32_t), intent(in) :: revs
    integer(c_int32_t), intent(in) :: right_branch; type(orbit_lambert_result_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_lambert_izzo_multi_f32(r1, r2, tof, mu, direction, revs, right_branch, out, detail)
  end subroutine orbit_lambert_izzo_multi_f32
  subroutine orbit_lambert_min_energy_f64(r1, r2, mu, direction, out, status, detail)
    real(c_double), intent(in) :: r1(3); real(c_double), intent(in) :: r2(3); real(c_double), intent(in) :: mu
    integer(c_int32_t), intent(in) :: direction; type(orbit_pair), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_lambert_min_energy(r1, r2, mu, direction, out, detail)
  end subroutine orbit_lambert_min_energy_f64
  subroutine orbit_lambert_min_energy_f32(r1, r2, mu, direction, out, status, detail)
    real(c_float), intent(in) :: r1(3); real(c_float), intent(in) :: r2(3); real(c_float), intent(in) :: mu
    integer(c_int32_t), intent(in) :: direction; type(orbit_pair_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_lambert_min_energy_f32(r1, r2, mu, direction, out, detail)
  end subroutine orbit_lambert_min_energy_f32
  subroutine orbit_lambert_parabolic_time_f64(r1, r2, mu, direction, out, status, detail)
    real(c_double), intent(in) :: r1(3); real(c_double), intent(in) :: r2(3); real(c_double), intent(in) :: mu
    integer(c_int32_t), intent(in) :: direction; real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_lambert_parabolic_time(r1, r2, mu, direction, out, detail)
  end subroutine orbit_lambert_parabolic_time_f64
  subroutine orbit_lambert_parabolic_time_f32(r1, r2, mu, direction, out, status, detail)
    real(c_float), intent(in) :: r1(3); real(c_float), intent(in) :: r2(3); real(c_float), intent(in) :: mu
    integer(c_int32_t), intent(in) :: direction; real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_lambert_parabolic_time_f32(r1, r2, mu, direction, out, detail)
  end subroutine orbit_lambert_parabolic_time_f32
  subroutine orbit_tle_checksum(line, out, status, detail)
    character(len=*), intent(in) :: line
    integer, intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    integer(c_int8_t) :: o8
    status = c_tle_checksum(line, int(len(line), c_int64_t), o8, detail)
    if (status == 0) out = int(o8)
  end subroutine orbit_tle_checksum
  subroutine orbit_parse_tle(line1, line2, out, status, detail)
    character(len=*), intent(in) :: line1; character(len=*), intent(in) :: line2; type(orbit_tle), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_parse_tle(line1, int(len(line1), c_int64_t), line2, int(len(line2), c_int64_t), &
      & out, detail)
  end subroutine orbit_parse_tle
  subroutine orbit_sgp4_init(tle, gravity, out, status, detail)
    type(orbit_tle), intent(in) :: tle; integer(c_int32_t), intent(in) :: gravity; type(orbit_sgp4), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_sgp4_init(tle, gravity, out, detail)
  end subroutine orbit_sgp4_init
  subroutine orbit_sgp4_propagate(model, minutes, out, status, detail)
    type(orbit_sgp4), intent(in) :: model; real(c_double), intent(in) :: minutes; type(orbit_state), intent(out) :: out
    integer(c_int32_t), intent(out) :: status; type(orbit_error_detail), intent(out), optional :: detail
    status = c_sgp4_propagate(model, minutes, out, detail)
  end subroutine orbit_sgp4_propagate
  subroutine orbit_cr3bp_mass_ratio_f64(m1, m2, out, status, detail)
    real(c_double), intent(in) :: m1
    real(c_double), intent(in) :: m2
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_mass_ratio(m1, m2, out, detail)
  end subroutine orbit_cr3bp_mass_ratio_f64
  subroutine orbit_cr3bp_mass_ratio_f32(m1, m2, out, status, detail)
    real(c_float), intent(in) :: m1
    real(c_float), intent(in) :: m2
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_mass_ratio_f32(m1, m2, out, detail)
  end subroutine orbit_cr3bp_mass_ratio_f32
  subroutine orbit_cr3bp_angular_rate_f64(mu_total, a, out, status, detail)
    real(c_double), intent(in) :: mu_total
    real(c_double), intent(in) :: a
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_angular_rate(mu_total, a, out, detail)
  end subroutine orbit_cr3bp_angular_rate_f64
  subroutine orbit_cr3bp_angular_rate_f32(mu_total, a, out, status, detail)
    real(c_float), intent(in) :: mu_total
    real(c_float), intent(in) :: a
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_angular_rate_f32(mu_total, a, out, detail)
  end subroutine orbit_cr3bp_angular_rate_f32
  subroutine orbit_cr3bp_time_to_si_f64(t, n, out, status, detail)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: n
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_time_to_si(t, n, out, detail)
  end subroutine orbit_cr3bp_time_to_si_f64
  subroutine orbit_cr3bp_time_to_si_f32(t, n, out, status, detail)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: n
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_time_to_si_f32(t, n, out, detail)
  end subroutine orbit_cr3bp_time_to_si_f32
  subroutine orbit_cr3bp_time_from_si_f64(t, n, out, status, detail)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: n
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_time_from_si(t, n, out, detail)
  end subroutine orbit_cr3bp_time_from_si_f64
  subroutine orbit_cr3bp_time_from_si_f32(t, n, out, status, detail)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: n
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_time_from_si_f32(t, n, out, detail)
  end subroutine orbit_cr3bp_time_from_si_f32
  subroutine orbit_lagrange_points_f64(m, out, status, detail)
    real(c_double), intent(in) :: m
    type(orbit_lagrange), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_lagrange_points(m, out, detail)
  end subroutine orbit_lagrange_points_f64
  subroutine orbit_lagrange_points_f32(m, out, status, detail)
    real(c_float), intent(in) :: m
    type(orbit_lagrange_f32), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_lagrange_points_f32(m, out, detail)
  end subroutine orbit_lagrange_points_f32
  subroutine orbit_cr3bp_to_si_f64(state, a, n, out, status, detail)
    type(orbit_state), intent(in) :: state
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: n
    type(orbit_state), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_to_si(state, a, n, out, detail)
  end subroutine orbit_cr3bp_to_si_f64
  subroutine orbit_cr3bp_to_si_f32(state, a, n, out, status, detail)
    type(orbit_state_f32), intent(in) :: state
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: n
    type(orbit_state_f32), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_to_si_f32(state, a, n, out, detail)
  end subroutine orbit_cr3bp_to_si_f32
  subroutine orbit_cr3bp_from_si_f64(state, a, n, out, status, detail)
    type(orbit_state), intent(in) :: state
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: n
    type(orbit_state), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_from_si(state, a, n, out, detail)
  end subroutine orbit_cr3bp_from_si_f64
  subroutine orbit_cr3bp_from_si_f32(state, a, n, out, status, detail)
    type(orbit_state_f32), intent(in) :: state
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: n
    type(orbit_state_f32), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_from_si_f32(state, a, n, out, detail)
  end subroutine orbit_cr3bp_from_si_f32
  subroutine orbit_cr3bp_acceleration_f64(r, v, m, out, status, detail)
    real(c_double), intent(in) :: r(3)
    real(c_double), intent(in) :: v(3)
    real(c_double), intent(in) :: m
    type(orbit_vector), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_acceleration(r, v, m, out, detail)
  end subroutine orbit_cr3bp_acceleration_f64
  subroutine orbit_cr3bp_acceleration_f32(r, v, m, out, status, detail)
    real(c_float), intent(in) :: r(3)
    real(c_float), intent(in) :: v(3)
    real(c_float), intent(in) :: m
    type(orbit_vector_f32), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_acceleration_f32(r, v, m, out, detail)
  end subroutine orbit_cr3bp_acceleration_f32
  subroutine orbit_jacobi_constant_f64(r, v, m, out, status, detail)
    real(c_double), intent(in) :: r(3)
    real(c_double), intent(in) :: v(3)
    real(c_double), intent(in) :: m
    real(c_double), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_jacobi_constant(r, v, m, out, detail)
  end subroutine orbit_jacobi_constant_f64
  subroutine orbit_jacobi_constant_f32(r, v, m, out, status, detail)
    real(c_float), intent(in) :: r(3)
    real(c_float), intent(in) :: v(3)
    real(c_float), intent(in) :: m
    real(c_float), intent(out) :: out; integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_jacobi_constant_f32(r, v, m, out, detail)
  end subroutine orbit_jacobi_constant_f32
  subroutine orbit_state_transition_matrix_f64(state, dt, mu, out, status, detail)
    type(orbit_state), intent(in) :: state
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: mu
    real(c_double), intent(out) :: out(36); integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_state_transition_matrix(state, dt, mu, out, detail)
  end subroutine orbit_state_transition_matrix_f64
  subroutine orbit_state_transition_matrix_f32(state, dt, mu, out, status, detail)
    type(orbit_state_f32), intent(in) :: state
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: mu
    real(c_float), intent(out) :: out(36); integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_state_transition_matrix_f32(state, dt, mu, out, detail)
  end subroutine orbit_state_transition_matrix_f32
  subroutine orbit_propagate_covariance_f64(state, cov, dt, mu, out, status, detail)
    type(orbit_state), intent(in) :: state
    real(c_double), intent(in) :: cov(36)
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: mu
    real(c_double), intent(out) :: out(36); integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_propagate_covariance(state, cov, dt, mu, out, detail)
  end subroutine orbit_propagate_covariance_f64
  subroutine orbit_propagate_covariance_f32(state, cov, dt, mu, out, status, detail)
    type(orbit_state_f32), intent(in) :: state
    real(c_float), intent(in) :: cov(36)
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: mu
    real(c_float), intent(out) :: out(36); integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_propagate_covariance_f32(state, cov, dt, mu, out, detail)
  end subroutine orbit_propagate_covariance_f32
  subroutine orbit_propagate_covariance_with_noise_f64(state, cov, noise, dt, mu, out, status, detail)
    type(orbit_state), intent(in) :: state
    real(c_double), intent(in) :: cov(36)
    real(c_double), intent(in) :: noise(36)
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: mu
    real(c_double), intent(out) :: out(36); integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_propagate_covariance_with_noise(state, cov, noise, dt, mu, out, detail)
  end subroutine orbit_propagate_covariance_with_noise_f64
  subroutine orbit_propagate_covariance_with_noise_f32(state, cov, noise, dt, mu, out, status, detail)
    type(orbit_state_f32), intent(in) :: state
    real(c_float), intent(in) :: cov(36)
    real(c_float), intent(in) :: noise(36)
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: mu
    real(c_float), intent(out) :: out(36); integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_propagate_covariance_with_noise_f32(state, cov, noise, dt, mu, out, detail)
  end subroutine orbit_propagate_covariance_with_noise_f32
end module ricemath_orbit
