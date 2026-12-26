! Fortran binding of the three-body and covariance functions of the ricemath orbit C library.
! Written by tools/capi/gen_fortran_three_body.py; do not edit by hand.
! Every subroutine ends with "status" (0 = success) and an optional "detail".
module ricemath_orbit_three_body
  use, intrinsic :: iso_c_binding
  use ricemath_orbit, only: orbit_error_detail, orbit_state, orbit_state_f32, orbit_vector, orbit_vector_f32
  implicit none
  private
  type, bind(C), public :: orbit_matrix6
    real(c_double) :: m(36)
  end type orbit_matrix6
  type, bind(C), public :: orbit_matrix6_f32
    real(c_float) :: m(36)
  end type orbit_matrix6_f32
  type, bind(C), public :: orbit_lagrange
    real(c_double) :: l1(3); real(c_double) :: l2(3); real(c_double) :: l3(3)
    real(c_double) :: l4(3); real(c_double) :: l5(3)
  end type orbit_lagrange
  type, bind(C), public :: orbit_lagrange_f32
    real(c_float) :: l1(3); real(c_float) :: l2(3); real(c_float) :: l3(3)
    real(c_float) :: l4(3); real(c_float) :: l5(3)
  end type orbit_lagrange_f32
  interface orbit_cr3bp_mass_ratio
    module procedure orbit_cr3bp_mass_ratio_f64, orbit_cr3bp_mass_ratio_f32
  end interface orbit_cr3bp_mass_ratio
  public :: orbit_cr3bp_mass_ratio
  interface orbit_cr3bp_angular_rate
    module procedure orbit_cr3bp_angular_rate_f64, orbit_cr3bp_angular_rate_f32
  end interface orbit_cr3bp_angular_rate
  public :: orbit_cr3bp_angular_rate
  interface orbit_cr3bp_time_to_si
    module procedure orbit_cr3bp_time_to_si_f64, orbit_cr3bp_time_to_si_f32
  end interface orbit_cr3bp_time_to_si
  public :: orbit_cr3bp_time_to_si
  interface orbit_cr3bp_time_from_si
    module procedure orbit_cr3bp_time_from_si_f64, orbit_cr3bp_time_from_si_f32
  end interface orbit_cr3bp_time_from_si
  public :: orbit_cr3bp_time_from_si
  interface orbit_lagrange_points
    module procedure orbit_lagrange_points_f64, orbit_lagrange_points_f32
  end interface orbit_lagrange_points
  public :: orbit_lagrange_points
  interface orbit_cr3bp_to_si
    module procedure orbit_cr3bp_to_si_f64, orbit_cr3bp_to_si_f32
  end interface orbit_cr3bp_to_si
  public :: orbit_cr3bp_to_si
  interface orbit_cr3bp_from_si
    module procedure orbit_cr3bp_from_si_f64, orbit_cr3bp_from_si_f32
  end interface orbit_cr3bp_from_si
  public :: orbit_cr3bp_from_si
  interface orbit_state_transition_matrix
    module procedure orbit_state_transition_matrix_f64, orbit_state_transition_matrix_f32
  end interface orbit_state_transition_matrix
  public :: orbit_state_transition_matrix
  interface orbit_propagate_covariance
    module procedure orbit_propagate_covariance_f64, orbit_propagate_covariance_f32
  end interface orbit_propagate_covariance
  public :: orbit_propagate_covariance
  interface orbit_propagate_covariance_with_noise
    module procedure orbit_propagate_covariance_with_noise_f64, orbit_propagate_covariance_with_noise_f32
  end interface orbit_propagate_covariance_with_noise
  public :: orbit_propagate_covariance_with_noise
  interface orbit_cr3bp_acceleration
    module procedure orbit_cr3bp_acceleration_f64, orbit_cr3bp_acceleration_f32
  end interface orbit_cr3bp_acceleration
  public :: orbit_cr3bp_acceleration
  interface orbit_jacobi_constant
    module procedure orbit_jacobi_constant_f64, orbit_jacobi_constant_f32
  end interface orbit_jacobi_constant
  public :: orbit_jacobi_constant
  interface
    function c_cr3bp_mass_ratio(m1, m2, out, detail) &
      bind(C, name="rm_orbit_cr3bp_mass_ratio") result(code)
      import
      real(c_double), value :: m1
      real(c_double), value :: m2
      real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_mass_ratio
    function c_cr3bp_mass_ratio_f32(m1, m2, out, detail) &
      bind(C, name="rm_orbit_cr3bp_mass_ratio_f32") result(code)
      import
      real(c_float), value :: m1
      real(c_float), value :: m2
      real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_mass_ratio_f32
    function c_cr3bp_angular_rate(mu_total, a, out, detail) &
      bind(C, name="rm_orbit_cr3bp_angular_rate") result(code)
      import
      real(c_double), value :: mu_total
      real(c_double), value :: a
      real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_angular_rate
    function c_cr3bp_angular_rate_f32(mu_total, a, out, detail) &
      bind(C, name="rm_orbit_cr3bp_angular_rate_f32") result(code)
      import
      real(c_float), value :: mu_total
      real(c_float), value :: a
      real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_angular_rate_f32
    function c_cr3bp_time_to_si(t, n, out, detail) &
      bind(C, name="rm_orbit_cr3bp_time_to_si") result(code)
      import
      real(c_double), value :: t
      real(c_double), value :: n
      real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_time_to_si
    function c_cr3bp_time_to_si_f32(t, n, out, detail) &
      bind(C, name="rm_orbit_cr3bp_time_to_si_f32") result(code)
      import
      real(c_float), value :: t
      real(c_float), value :: n
      real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_time_to_si_f32
    function c_cr3bp_time_from_si(t, n, out, detail) &
      bind(C, name="rm_orbit_cr3bp_time_from_si") result(code)
      import
      real(c_double), value :: t
      real(c_double), value :: n
      real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_time_from_si
    function c_cr3bp_time_from_si_f32(t, n, out, detail) &
      bind(C, name="rm_orbit_cr3bp_time_from_si_f32") result(code)
      import
      real(c_float), value :: t
      real(c_float), value :: n
      real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_time_from_si_f32
    function c_lagrange_points(m, out, detail) &
      bind(C, name="rm_orbit_lagrange_points") result(code)
      import
      real(c_double), value :: m
      type(orbit_lagrange), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_lagrange_points
    function c_lagrange_points_f32(m, out, detail) &
      bind(C, name="rm_orbit_lagrange_points_f32") result(code)
      import
      real(c_float), value :: m
      type(orbit_lagrange_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_lagrange_points_f32
    function c_cr3bp_to_si(state, a, n, out, detail) &
      bind(C, name="rm_orbit_cr3bp_to_si") result(code)
      import
      type(orbit_state), intent(in) :: state
      real(c_double), value :: a
      real(c_double), value :: n
      type(orbit_state), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_to_si
    function c_cr3bp_to_si_f32(state, a, n, out, detail) &
      bind(C, name="rm_orbit_cr3bp_to_si_f32") result(code)
      import
      type(orbit_state_f32), intent(in) :: state
      real(c_float), value :: a
      real(c_float), value :: n
      type(orbit_state_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_to_si_f32
    function c_cr3bp_from_si(state, a, n, out, detail) &
      bind(C, name="rm_orbit_cr3bp_from_si") result(code)
      import
      type(orbit_state), intent(in) :: state
      real(c_double), value :: a
      real(c_double), value :: n
      type(orbit_state), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_from_si
    function c_cr3bp_from_si_f32(state, a, n, out, detail) &
      bind(C, name="rm_orbit_cr3bp_from_si_f32") result(code)
      import
      type(orbit_state_f32), intent(in) :: state
      real(c_float), value :: a
      real(c_float), value :: n
      type(orbit_state_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_from_si_f32
    function c_state_transition_matrix(state, dt, mu, out, detail) &
      bind(C, name="rm_orbit_state_transition_matrix") result(code)
      import
      type(orbit_state), intent(in) :: state
      real(c_double), value :: dt
      real(c_double), value :: mu
      type(orbit_matrix6), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_state_transition_matrix
    function c_state_transition_matrix_f32(state, dt, mu, out, detail) &
      bind(C, name="rm_orbit_state_transition_matrix_f32") result(code)
      import
      type(orbit_state_f32), intent(in) :: state
      real(c_float), value :: dt
      real(c_float), value :: mu
      type(orbit_matrix6_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_state_transition_matrix_f32
    function c_propagate_covariance(state, cov, dt, mu, out, detail) &
      bind(C, name="rm_orbit_propagate_covariance") result(code)
      import
      type(orbit_state), intent(in) :: state
      type(orbit_matrix6), intent(in) :: cov
      real(c_double), value :: dt
      real(c_double), value :: mu
      type(orbit_matrix6), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_propagate_covariance
    function c_propagate_covariance_f32(state, cov, dt, mu, out, detail) &
      bind(C, name="rm_orbit_propagate_covariance_f32") result(code)
      import
      type(orbit_state_f32), intent(in) :: state
      type(orbit_matrix6_f32), intent(in) :: cov
      real(c_float), value :: dt
      real(c_float), value :: mu
      type(orbit_matrix6_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_propagate_covariance_f32
    function c_propagate_covariance_with_noise(state, cov, noise, dt, mu, out, detail) &
      bind(C, name="rm_orbit_propagate_covariance_with_noise") result(code)
      import
      type(orbit_state), intent(in) :: state
      type(orbit_matrix6), intent(in) :: cov
      type(orbit_matrix6), intent(in) :: noise
      real(c_double), value :: dt
      real(c_double), value :: mu
      type(orbit_matrix6), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_propagate_covariance_with_noise
    function c_propagate_covariance_with_noise_f32(state, cov, noise, dt, mu, out, detail) &
      bind(C, name="rm_orbit_propagate_covariance_with_noise_f32") result(code)
      import
      type(orbit_state_f32), intent(in) :: state
      type(orbit_matrix6_f32), intent(in) :: cov
      type(orbit_matrix6_f32), intent(in) :: noise
      real(c_float), value :: dt
      real(c_float), value :: mu
      type(orbit_matrix6_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_propagate_covariance_with_noise_f32
    function c_cr3bp_acceleration(r, v, m, out, detail) &
      bind(C, name="rm_orbit_cr3bp_acceleration") result(code)
      import
      real(c_double), intent(in) :: r(3)
      real(c_double), intent(in) :: v(3)
      real(c_double), value :: m
      type(orbit_vector), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_acceleration
    function c_cr3bp_acceleration_f32(r, v, m, out, detail) &
      bind(C, name="rm_orbit_cr3bp_acceleration_f32") result(code)
      import
      real(c_float), intent(in) :: r(3)
      real(c_float), intent(in) :: v(3)
      real(c_float), value :: m
      type(orbit_vector_f32), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_cr3bp_acceleration_f32
    function c_jacobi_constant(r, v, m, out, detail) &
      bind(C, name="rm_orbit_jacobi_constant") result(code)
      import
      real(c_double), intent(in) :: r(3)
      real(c_double), intent(in) :: v(3)
      real(c_double), value :: m
      real(c_double), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_constant
    function c_jacobi_constant_f32(r, v, m, out, detail) &
      bind(C, name="rm_orbit_jacobi_constant_f32") result(code)
      import
      real(c_float), intent(in) :: r(3)
      real(c_float), intent(in) :: v(3)
      real(c_float), value :: m
      real(c_float), intent(out) :: out
      type(orbit_error_detail), intent(out), optional :: detail
      integer(c_int32_t) :: code
    end function c_jacobi_constant_f32
  end interface
contains
  subroutine orbit_cr3bp_mass_ratio_f64(m1, m2, out, status, detail)
    real(c_double), intent(in) :: m1
    real(c_double), intent(in) :: m2
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_mass_ratio(m1, m2, out, detail)
  end subroutine orbit_cr3bp_mass_ratio_f64
  subroutine orbit_cr3bp_mass_ratio_f32(m1, m2, out, status, detail)
    real(c_float), intent(in) :: m1
    real(c_float), intent(in) :: m2
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_mass_ratio_f32(m1, m2, out, detail)
  end subroutine orbit_cr3bp_mass_ratio_f32
  subroutine orbit_cr3bp_angular_rate_f64(mu_total, a, out, status, detail)
    real(c_double), intent(in) :: mu_total
    real(c_double), intent(in) :: a
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_angular_rate(mu_total, a, out, detail)
  end subroutine orbit_cr3bp_angular_rate_f64
  subroutine orbit_cr3bp_angular_rate_f32(mu_total, a, out, status, detail)
    real(c_float), intent(in) :: mu_total
    real(c_float), intent(in) :: a
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_angular_rate_f32(mu_total, a, out, detail)
  end subroutine orbit_cr3bp_angular_rate_f32
  subroutine orbit_cr3bp_time_to_si_f64(t, n, out, status, detail)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: n
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_time_to_si(t, n, out, detail)
  end subroutine orbit_cr3bp_time_to_si_f64
  subroutine orbit_cr3bp_time_to_si_f32(t, n, out, status, detail)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: n
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_time_to_si_f32(t, n, out, detail)
  end subroutine orbit_cr3bp_time_to_si_f32
  subroutine orbit_cr3bp_time_from_si_f64(t, n, out, status, detail)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: n
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_time_from_si(t, n, out, detail)
  end subroutine orbit_cr3bp_time_from_si_f64
  subroutine orbit_cr3bp_time_from_si_f32(t, n, out, status, detail)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: n
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_time_from_si_f32(t, n, out, detail)
  end subroutine orbit_cr3bp_time_from_si_f32
  subroutine orbit_lagrange_points_f64(m, out, status, detail)
    real(c_double), intent(in) :: m
    type(orbit_lagrange), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_lagrange_points(m, out, detail)
  end subroutine orbit_lagrange_points_f64
  subroutine orbit_lagrange_points_f32(m, out, status, detail)
    real(c_float), intent(in) :: m
    type(orbit_lagrange_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_lagrange_points_f32(m, out, detail)
  end subroutine orbit_lagrange_points_f32
  subroutine orbit_cr3bp_to_si_f64(state, a, n, out, status, detail)
    type(orbit_state), intent(in) :: state
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: n
    type(orbit_state), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_to_si(state, a, n, out, detail)
  end subroutine orbit_cr3bp_to_si_f64
  subroutine orbit_cr3bp_to_si_f32(state, a, n, out, status, detail)
    type(orbit_state_f32), intent(in) :: state
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: n
    type(orbit_state_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_to_si_f32(state, a, n, out, detail)
  end subroutine orbit_cr3bp_to_si_f32
  subroutine orbit_cr3bp_from_si_f64(state, a, n, out, status, detail)
    type(orbit_state), intent(in) :: state
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: n
    type(orbit_state), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_from_si(state, a, n, out, detail)
  end subroutine orbit_cr3bp_from_si_f64
  subroutine orbit_cr3bp_from_si_f32(state, a, n, out, status, detail)
    type(orbit_state_f32), intent(in) :: state
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: n
    type(orbit_state_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_from_si_f32(state, a, n, out, detail)
  end subroutine orbit_cr3bp_from_si_f32
  subroutine orbit_state_transition_matrix_f64(state, dt, mu, out, status, detail)
    type(orbit_state), intent(in) :: state
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: mu
    type(orbit_matrix6), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_state_transition_matrix(state, dt, mu, out, detail)
  end subroutine orbit_state_transition_matrix_f64
  subroutine orbit_state_transition_matrix_f32(state, dt, mu, out, status, detail)
    type(orbit_state_f32), intent(in) :: state
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: mu
    type(orbit_matrix6_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_state_transition_matrix_f32(state, dt, mu, out, detail)
  end subroutine orbit_state_transition_matrix_f32
  subroutine orbit_propagate_covariance_f64(state, cov, dt, mu, out, status, detail)
    type(orbit_state), intent(in) :: state
    type(orbit_matrix6), intent(in) :: cov
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: mu
    type(orbit_matrix6), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_propagate_covariance(state, cov, dt, mu, out, detail)
  end subroutine orbit_propagate_covariance_f64
  subroutine orbit_propagate_covariance_f32(state, cov, dt, mu, out, status, detail)
    type(orbit_state_f32), intent(in) :: state
    type(orbit_matrix6_f32), intent(in) :: cov
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: mu
    type(orbit_matrix6_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_propagate_covariance_f32(state, cov, dt, mu, out, detail)
  end subroutine orbit_propagate_covariance_f32
  subroutine orbit_propagate_covariance_with_noise_f64(state, cov, noise, dt, mu, out, status, detail)
    type(orbit_state), intent(in) :: state
    type(orbit_matrix6), intent(in) :: cov
    type(orbit_matrix6), intent(in) :: noise
    real(c_double), intent(in) :: dt
    real(c_double), intent(in) :: mu
    type(orbit_matrix6), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_propagate_covariance_with_noise(state, cov, noise, dt, mu, out, detail)
  end subroutine orbit_propagate_covariance_with_noise_f64
  subroutine orbit_propagate_covariance_with_noise_f32(state, cov, noise, dt, mu, out, status, detail)
    type(orbit_state_f32), intent(in) :: state
    type(orbit_matrix6_f32), intent(in) :: cov
    type(orbit_matrix6_f32), intent(in) :: noise
    real(c_float), intent(in) :: dt
    real(c_float), intent(in) :: mu
    type(orbit_matrix6_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_propagate_covariance_with_noise_f32(state, cov, noise, dt, mu, out, detail)
  end subroutine orbit_propagate_covariance_with_noise_f32
  subroutine orbit_cr3bp_acceleration_f64(r, v, m, out, status, detail)
    real(c_double), intent(in) :: r(3)
    real(c_double), intent(in) :: v(3)
    real(c_double), intent(in) :: m
    type(orbit_vector), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_acceleration(r, v, m, out, detail)
  end subroutine orbit_cr3bp_acceleration_f64
  subroutine orbit_cr3bp_acceleration_f32(r, v, m, out, status, detail)
    real(c_float), intent(in) :: r(3)
    real(c_float), intent(in) :: v(3)
    real(c_float), intent(in) :: m
    type(orbit_vector_f32), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_cr3bp_acceleration_f32(r, v, m, out, detail)
  end subroutine orbit_cr3bp_acceleration_f32
  subroutine orbit_jacobi_constant_f64(r, v, m, out, status, detail)
    real(c_double), intent(in) :: r(3)
    real(c_double), intent(in) :: v(3)
    real(c_double), intent(in) :: m
    real(c_double), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_jacobi_constant(r, v, m, out, detail)
  end subroutine orbit_jacobi_constant_f64
  subroutine orbit_jacobi_constant_f32(r, v, m, out, status, detail)
    real(c_float), intent(in) :: r(3)
    real(c_float), intent(in) :: v(3)
    real(c_float), intent(in) :: m
    real(c_float), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(orbit_error_detail), intent(out), optional :: detail
    status = c_jacobi_constant_f32(r, v, m, out, detail)
  end subroutine orbit_jacobi_constant_f32
end module ricemath_orbit_three_body
