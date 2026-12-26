program three_body_example
  use ricemath_orbit
  implicit none
  type(orbit_lagrange) :: points
  type(orbit_state) :: start
  real(dp) :: mass_ratio, jacobi, cov(36), later(36)
  integer :: status, i

  ! The Earth and the Moon: masses in kg.
  call orbit_cr3bp_mass_ratio(5.972e24_dp, 7.342e22_dp, mass_ratio, status)
  print '(a,f10.6)', 'mass ratio:', mass_ratio

  ! The five Lagrange points, then the Jacobi constant of a body at rest at L1.
  call orbit_lagrange_points(mass_ratio, points, status)
  print '(a,f10.6)', 'L1 x:', points%l1(1)
  call orbit_jacobi_constant(points%l1, [0.0_dp, 0.0_dp, 0.0_dp], mass_ratio, jacobi, status)
  print '(a,f10.6)', 'Jacobi constant at L1:', jacobi

  ! A covariance of 1e-6 on each position part and 1e-12 on each velocity part, after a quarter orbit.
  start = orbit_state([1.0_dp, 0.0_dp, 0.0_dp], [0.0_dp, 1.0_dp, 0.0_dp])
  cov = 0.0_dp
  do i = 0, 2
    cov(7 * i + 1) = 1.0e-6_dp
    cov(7 * (i + 3) + 1) = 1.0e-12_dp
  end do
  call orbit_propagate_covariance(start, cov, 1.5707963267948966_dp, 1.0_dp, later, status)
  print '(a,es12.4)', 'position variance x:', later(1)

  ! A bad input gives a status that is not zero.
  call orbit_cr3bp_mass_ratio(1.0_dp, 2.0_dp, mass_ratio, status)
  print '(a,a)', 'bad input: ', orbit_error_kind_name(status)
end program three_body_example
