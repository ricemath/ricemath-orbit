program orbit_example
  use ricemath_orbit
  implicit none
  type(orbit_state) :: start, later
  type(orbit_error_detail) :: detail
  integer :: status
  real(dp) :: nu

  ! A satellite 7000 km from the centre of the Earth, moving at 7.5 km/s.
  start = orbit_state([7000.0_dp, 0.0_dp, 0.0_dp], [0.0_dp, 7.5_dp, 0.0_dp])
  call orbit_propagate(start, 600.0_dp, 398600.4418_dp, later, status, detail)
  if (status /= 0) then
    print '(a)', 'error: ' // orbit_error_kind_name(status) // ': ' // orbit_detail_reason(detail)
    error stop 1
  end if
  print '(a,3f12.3)', 'position after 600 s (km):', later%r

  call orbit_true_from_eccentric(1.0_dp, 0.1_dp, nu, status)
  print '(a,f10.6)', 'true anomaly (rad):', nu

  ! A bad input gives a status that is not zero.
  call orbit_true_from_eccentric(1.0_dp, 1.5_dp, nu, status, detail)
  print '(a,a)', 'bad input: ', orbit_error_kind_name(status)
end program orbit_example
