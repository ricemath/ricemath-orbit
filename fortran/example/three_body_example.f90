program three_body_example
  use ricemath_orbit
  use ricemath_orbit_three_body
  implicit none
  type(orbit_lagrange) :: points
  type(orbit_error_detail) :: detail
  integer :: status
  real(dp) :: m, c

  ! The mass ratio of the Earth and the Moon, then the first Lagrange point and its Jacobi constant.
  call orbit_cr3bp_mass_ratio(81.30056_dp, 1.0_dp, m, status)
  print '(a,f10.7)', 'mass ratio:', m
  call orbit_lagrange_points(m, points, status)
  print '(a,f10.6)', 'L1 x (distance unit):', points%l1(1)
  call orbit_jacobi_constant(points%l1, [0.0_dp, 0.0_dp, 0.0_dp], m, c, status)
  print '(a,f10.6)', 'Jacobi constant at L1:', c

  ! A mass ratio above one half gives a status that is not zero.
  call orbit_cr3bp_mass_ratio(1.0_dp, 2.0_dp, m, status, detail)
  print '(a,a)', 'bad input: ', orbit_error_kind_name(status)
end program three_body_example
