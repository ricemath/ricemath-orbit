! Tests of the measured generics: plain calls unchanged, reference table, covariance, exact inputs,
! errors and range notes. The reference table is tests/data/uncertain_reference.tsv.
program test_measured
  use, intrinsic :: iso_c_binding
  use ricemath_orbit
  use ricemath_orbit_measured
  implicit none
  integer :: nfail, nrows
  nfail = 0; nrows = 0
  call plain_unchanged()
  call reference_rows()
  call covariance_and_exact()
  call errors_and_notes()
  if (nrows < 100) call fail('too few reference rows replayed')
  if (nfail /= 0) error stop 'measured tests failed'
  print '(a,i0,a)', 'measured tests passed: ', nrows, ' reference rows'
contains
  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    nfail = nfail + 1
    print '(2a)', 'FAIL: ', msg
  end subroutine fail

  function m(x, s) result(r)
    real(dp), intent(in) :: x, s
    type(orbit_measured) :: r
    r = orbit_measured(x, s)
  end function m

  subroutine plain_unchanged()
    real(dp) :: plain
    type(orbit_measured_out) :: o
    integer(c_int32_t) :: st, st2
    call orbit_true_from_eccentric(0.5_dp, 0.3_dp, plain, st)
    call orbit_true_from_eccentric(m(0.5_dp, 0.01_dp), m(0.3_dp, 0.01_dp), o, st2)
    if (st /= 0 .or. st2 /= 0) call fail('status')
    if (transfer(plain, 0_c_int64_t) /= transfer(o%value, 0_c_int64_t)) call fail('nominal bits differ from plain')
    call orbit_true_from_eccentric(0.5_dp, 1.5_dp, plain, st)
    if (st == 0) call fail('plain error lost')
  end subroutine plain_unchanged

  ! Evaluate a function of the table: nominal inputs x, a common standard deviation sd.
  subroutine eval(fn, x, sd, n, names, val, gr, st)
    character(len=*), intent(in) :: fn
    real(dp), intent(in) :: x(:), sd
    integer, intent(out) :: n
    character(len=16), intent(out) :: names(8)
    real(dp), intent(out) :: val(8), gr(8, 10)
    integer(c_int32_t), intent(out) :: st
    type(orbit_measured) :: a(10)
    type(orbit_measured_out) :: o1, o3(3), o4(4)
    real(dp) :: g1(1, 10), g3(3, 10), g4(4, 10)
    integer :: i
    val = 0; gr = 0; names = ''; n = 1; st = 0
    do i = 1, size(x)
      a(i) = m(x(i), sd)
    end do
    select case (fn)
    case ('true_from_eccentric')
      call orbit_true_from_eccentric(a(1), a(2), o1, st, grad=g1(:, 1:2))
    case ('eccentric_from_true')
      call orbit_eccentric_from_true(a(1), a(2), o1, st, grad=g1(:, 1:2))
    case ('mean_from_eccentric')
      call orbit_mean_from_eccentric(a(1), a(2), o1, st, grad=g1(:, 1:2))
    case ('true_from_hyperbolic')
      call orbit_true_from_hyperbolic(a(1), a(2), o1, st, grad=g1(:, 1:2))
    case ('hyperbolic_from_true')
      call orbit_hyperbolic_from_true(a(1), a(2), o1, st, grad=g1(:, 1:2))
    case ('mean_from_hyperbolic')
      call orbit_mean_from_hyperbolic(a(1), a(2), o1, st, grad=g1(:, 1:2))
    case ('eccentric_from_mean')
      call orbit_eccentric_from_mean(a(1), a(2), o1, st, grad=g1(:, 1:2))
    case ('hyperbolic_from_mean')
      call orbit_hyperbolic_from_mean(a(1), a(2), o1, st, grad=g1(:, 1:2))
    case ('true_from_parabolic_mean')
      call orbit_true_from_parabolic_mean(a(1), o1, st, grad=g1(:, 1:1))
    case ('parabolic_mean_from_true')
      call orbit_parabolic_mean_from_true(a(1), o1, st, grad=g1(:, 1:1))
    case ('stumpff_c2')
      call orbit_stumpff_c2(a(1), o1, st, grad=g1(:, 1:1))
    case ('stumpff_c3')
      call orbit_stumpff_c3(a(1), o1, st, grad=g1(:, 1:1))
    case ('flight_path_angle')
      call orbit_flight_path_angle(a(1), a(2), o1, st, grad=g1(:, 1:2))
    case ('radius_at_true')
      call orbit_radius_at_true(a(1), a(2), a(3), o1, st, grad=g1(:, 1:3))
    case ('speed_at_true')
      call orbit_speed_at_true(a(1), a(2), a(3), a(4), o1, st, grad=g1(:, 1:4))
    case ('true_at_radius')
      call orbit_true_at_radius(a(1), a(2), a(3), o1, st, grad=g1(:, 1:3))
    case ('plane_change')
      call orbit_plane_change(a(1), a(2), o1, st, grad=g1(:, 1:2))
    case ('combined_plane_change')
      call orbit_combined_plane_change(a(1), a(2), a(3), o1, st, grad=g1(:, 1:3))
    case ('departure_delta_v')
      call orbit_departure_delta_v(a(1), a(2), a(3), o1, st, grad=g1(:, 1:3))
    case ('rendezvous_phase_angle')
      call orbit_rendezvous_phase_angle(a(1), a(2), a(3), o1, st, grad=g1(:, 1:3))
    case ('universal_anomaly')
      call orbit_universal_anomaly(a(1), a(2), a(3), a(4), a(5), o1, st, grad=g1(:, 1:5))
    case ('nodal_period')
      call orbit_nodal_period(a(1), a(2), a(3), a(4), a(5), a(6), o1, st, grad=g1(:, 1:6))
    case ('apsidal_period')
      call orbit_apsidal_period(a(1), a(2), a(3), a(4), a(5), a(6), o1, st, grad=g1(:, 1:6))
    case ('sun_synchronous_inclination')
      call orbit_sun_synchronous_inclination(a(1), a(2), a(3), a(4), a(5), a(6), o1, st, grad=g1(:, 1:6))
    case ('sun_synchronous_semi_major_axis')
      call orbit_sun_synchronous_semi_major_axis(a(1), a(2), a(3), a(4), a(5), a(6), o1, st, grad=g1(:, 1:6))
    case ('mean_longitude_from_true')
      call orbit_mean_longitude_from_true(a(1), a(2), a(3), o1, st, grad=g1(:, 1:3))
    case ('eccentric_longitude_from_mean')
      call orbit_eccentric_longitude_from_mean(a(1), a(2), a(3), o1, st, grad=g1(:, 1:3))
    case ('true_longitude_from_mean')
      call orbit_true_longitude_from_mean(a(1), a(2), a(3), o1, st, grad=g1(:, 1:3))
    case ('hohmann')
      n = 3; names(1:3) = [character(len=16) :: 'dv1', 'dv2', 'tof']
      call orbit_hohmann(a(1), a(2), a(3), o3, st, grad=g3(:, 1:3))
    case ('j2_rates')
      n = 3; names(1:3) = [character(len=16) :: 'raan_dot', 'argp_dot', 'mean_anomaly_dot']
      call orbit_j2_rates(a(1), a(2), a(3), a(4), a(5), a(6), o3, st, grad=g3(:, 1:6))
    case ('bielliptic')
      n = 4; names(1:4) = [character(len=16) :: 'dv1', 'dv2', 'dv3', 'tof']
      call orbit_bielliptic(a(1), a(2), a(3), a(4), o4, st, grad=g4(:, 1:4))
    case default
      n = -1; return
    end select
    if (st /= 0) return
    select case (n)
    case (1)
      val(1) = o1%value; gr(1, :) = g1(1, :); names(1) = ''
    case (3)
      val(1:3) = o3%value; gr(1:3, :) = g3
    case (4)
      val(1:4) = o4%value; gr(1:4, :) = g4
    end select
  end subroutine eval

  subroutine reference_rows()
    integer :: unit, ios, tab(4), n, k, slot, i, nv
    character(len=4096) :: line
    character(len=64) :: fn, key, outname
    real(dp) :: x(10), refv, refd, val(8), gr(8, 10)
    character(len=16) :: names(8)
    integer(c_int32_t) :: st
    character(len=256) :: path
    call get_environment_variable('RICEMATH_REFERENCE', path, status=ios)
    if (ios /= 0) path = '../tests/data/uncertain_reference.tsv'
    open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 'cannot open the reference table'
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      tab(1) = index(line, achar(9))
      tab(2) = tab(1) + index(line(tab(1) + 1:), achar(9))
      tab(3) = tab(2) + index(line(tab(2) + 1:), achar(9))
      tab(4) = tab(3) + index(line(tab(3) + 1:), achar(9))
      key = line(1:tab(1) - 1)
      read (line(tab(1) + 1:tab(2) - 1), *) slot
      call parse_list(line(tab(2) + 1:tab(3) - 1), x, nv)
      read (line(tab(3) + 1:tab(4) - 1), *) refv
      read (line(tab(4) + 1:), *) refd
      k = index(key, ':')
      fn = key; outname = ''
      if (k > 0) then
        fn = key(1:k - 1); outname = key(k + 1:)
      end if
      call eval(trim(fn), x(1:nv), 1.0e-9_dp, n, names, val, gr, st)
      if (n < 0) cycle
      if (st /= 0) then
        call fail('status for '//trim(key)); cycle
      end if
      i = 1
      if (n > 1) then
        do i = 1, n
          if (trim(names(i)) == trim(outname)) exit
        end do
        if (i > n) then
          call fail('output name '//trim(key)); cycle
        end if
      end if
      nrows = nrows + 1
      if (.not. close_to(val(i), refv)) call fail('value '//trim(key))
      if (.not. close_to(gr(i, slot + 1), refd)) call fail('gradient '//trim(key))
    end do
    close (unit)
  end subroutine reference_rows

  pure function close_to(a, b) result(ok)
    real(dp), intent(in) :: a, b
    logical :: ok
    ok = abs(a - b) <= merge(1.0e-13_dp, 1.0e-9_dp * abs(b), b == 0.0_dp)
  end function close_to

  subroutine parse_list(s, x, n)
    character(len=*), intent(in) :: s
    real(dp), intent(out) :: x(10)
    integer, intent(out) :: n
    integer :: p, q
    n = 0; p = 1
    do while (p <= len_trim(s))
      q = index(s(p:), ',')
      n = n + 1
      if (q == 0) then
        read (s(p:), *) x(n); exit
      end if
      read (s(p:p + q - 2), *) x(n)
      p = p + q
    end do
  end subroutine parse_list

  subroutine covariance_and_exact()
    type(orbit_measured_out) :: o
    real(dp) :: g(1, 2), c(2, 2), s1, s2, rho, var
    integer(c_int32_t) :: st
    s1 = 0.01_dp; s2 = 0.02_dp; rho = 0.5_dp
    call orbit_true_from_eccentric(m(0.5_dp, s1), m(0.3_dp, s2), o, st, grad=g)
    var = (g(1, 1) * s1)**2 + (g(1, 2) * s2)**2
    if (.not. close_to(o%std_dev**2, var)) call fail('omitted correlation is not identity')
    c = reshape([1.0_dp, rho, rho, 1.0_dp], [2, 2])
    call orbit_true_from_eccentric(m(0.5_dp, s1), m(0.3_dp, s2), o, st, corr=c)
    var = var + 2 * rho * g(1, 1) * g(1, 2) * s1 * s2
    if (.not. close_to(o%std_dev**2, var)) call fail('correlated variance')
    call orbit_true_from_eccentric(m(0.5_dp, s1), m(0.3_dp, 0.0_dp), o, st, corr=c)
    if (.not. close_to(o%std_dev, abs(g(1, 1)) * s1)) call fail('exact input adds variance')
    call orbit_true_from_eccentric(m(0.5_dp, 0.0_dp), m(0.3_dp, 0.0_dp), o, st)
    if (o%std_dev /= 0.0_dp .or. st /= 0) call fail('all exact inputs')
    call orbit_true_from_eccentric(m(0.5_dp, s1), m(0.3_dp, s2), o, st, corr=reshape([1.0_dp, 2.0_dp, 2.0_dp, 1.0_dp], [2, 2]))
    if (st == 0) call fail('bad correlation accepted')
  end subroutine covariance_and_exact

  subroutine errors_and_notes()
    type(orbit_measured_out) :: o, p(3)
    type(orbit_error_detail) :: d
    integer(c_int32_t) :: st
    call orbit_true_from_eccentric(m(0.5_dp, -0.01_dp), m(0.3_dp, 0.01_dp), o, st, detail=d)
    if (st == 0 .or. d%field(1) /= 's') call fail('negative std_dev error')
    call orbit_true_from_eccentric(m(0.5_dp, 0.01_dp), m(1.5_dp, 0.01_dp), o, st, detail=d)
    if (st == 0 .or. d%field(1) /= 'e') call fail('nominal error keeps plain field')
    call orbit_true_from_eccentric(m(0.5_dp, 0.01_dp), m(0.995_dp, 0.01_dp), o, st)
    if (st /= 0 .or. orbit_note_kind(o%note) /= orbit_note_near_limit .or. orbit_note_position(o%note) /= 1) &
      call fail('range warning note')
    if (index(orbit_note_text(o%note), 'near_limit') == 0) call fail('note text')
    if (o%value /= o%value) call fail('range warning keeps the value')
    call orbit_hohmann(m(1.0_dp, 0.0_dp), m(2.0_dp, 0.0_dp), m(1.0_dp, 0.0_dp), p, st)
    if (any(p%std_dev /= 0.0_dp) .or. any(p%note /= 0)) call fail('hohmann exact')
    call orbit_phasing(m(1.0_dp, 0.01_dp), m(1.0_dp, 0.01_dp), 1, m(1.0_dp, 0.0_dp), p, st)
    if (st /= 0) call fail('phasing with exact revs')
    call orbit_phasing(m(1.0_dp, 0.01_dp), m(1.0_dp, 0.01_dp), -1, m(1.0_dp, 0.0_dp), p, st)
    if (st == 0) call fail('negative revs')
    call orbit_time_of_flight(m(1.0_dp, 0.0_dp), m(0.0_dp, 0.0_dp), m(0.0_dp, 0.0_dp), &
                              m(6.283185307179586_dp - 0.001_dp, 0.01_dp), m(1.0_dp, 0.0_dp), o, st)
    if (st == 0) call fail('jump with no available output must be an error')
  end subroutine errors_and_notes
end program test_measured
