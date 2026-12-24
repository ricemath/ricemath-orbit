! Checks the plain API of the Fortran module: version, error kinds and details, vectors, both kinds.
program test_api
  use, intrinsic :: iso_c_binding
  use ricemath_orbit
  implicit none
  integer :: st, nfail
  real(dp) :: x, a(3), b(3)
  real(sp) :: xs, as(3)
  type(orbit_vector) :: vec
  type(orbit_error_detail) :: detail

  nfail = 0
  if (len(orbit_version()) == 0) call fail('version is empty')
  if (orbit_error_kind_name(orbit_invalid_input) /= 'invalid_input') call fail('kind name ' // orbit_error_kind_name(1))

  call orbit_true_from_eccentric(0.0_dp, 0.0_dp, x, st)
  if (st /= 0 .or. x /= 0.0_dp) call fail('true_from_eccentric(0,0)')

  call orbit_true_from_eccentric(1.0_dp, 1.5_dp, x, st, detail)
  if (orbit_error_kind(st) /= orbit_invalid_input) call fail('eccentricity 1.5 must be invalid')
  if (len(orbit_detail_reason(detail)) == 0) call fail('detail reason is empty')

  a = [1.0_dp, 2.0_dp, 2.0_dp]
  b = [0.0_dp, 1.0_dp, 0.0_dp]
  call orbit_norm(a, x, st)
  if (st /= 0 .or. abs(x - 3.0_dp) > 1.0e-15_dp) call fail('norm')
  call orbit_dot(a, b, x, st)
  if (st /= 0 .or. x /= 2.0_dp) call fail('dot')
  call orbit_cross(a, b, vec, st)
  if (st /= 0 .or. vec%v(1) /= -2.0_dp .or. vec%v(2) /= 0.0_dp .or. vec%v(3) /= 1.0_dp) call fail('cross')
  call orbit_add(a, b, vec, st)
  if (st /= 0 .or. vec%v(2) /= 3.0_dp) call fail('add')
  call orbit_scale(2.0_dp, a, vec, st)
  if (st /= 0 .or. vec%v(3) /= 4.0_dp) call fail('scale')

  as = [3.0_sp, 4.0_sp, 0.0_sp]
  call orbit_norm(as, xs, st)
  if (st /= 0 .or. xs /= 5.0_sp) call fail('norm single')
  call orbit_true_from_eccentric(0.0_sp, 0.0_sp, xs, st)
  if (st /= 0 .or. xs /= 0.0_sp) call fail('true_from_eccentric single')

  call orbit_hohmann_check()
  if (nfail > 0) error stop 'api test failed'
  print '(a)', 'api test passed'

contains

  subroutine orbit_hohmann_check()
    type(orbit_hohmann_result) :: h
    call orbit_hohmann(7000.0_dp, 42164.0_dp, 398600.4418_dp, h, st)
    if (st /= 0 .or. abs(h%dv1 - 2.3367957823862033_dp) > 1.0e-12_dp) call fail('hohmann dv1')
  end subroutine orbit_hohmann_check

  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    nfail = nfail + 1
    print '(a)', 'FAIL ' // msg
  end subroutine fail

end program test_api
