! Replays the TLE and SGP4 reference tables of the repository through the Fortran module.
program test_tle_sgp4
  use, intrinsic :: iso_c_binding
  use ricemath_orbit
  implicit none
  character(len=*), parameter :: sample1 = &
    '1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753'
  character(len=*), parameter :: sample2 = &
    '2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667'
  character(len=256) :: path
  integer :: ios, nfail

  nfail = 0
  call get_environment_variable('RICEMATH_DATA', path, status=ios)
  if (ios /= 0) path = '../tests/data'
  call replay_tle(trim(path)//'/tle.tsv')
  call replay_sgp4(trim(path)//'/sgp4.tsv')
  if (nfail > 0) error stop 'tle or sgp4 replay failed'

contains

  subroutine replay_tle(file)
    character(len=*), intent(in) :: file
    character(len=8192) :: line
    character(len=512) :: f(24)
    type(orbit_tle) :: t
    integer :: unit, st, nparse, nerr, nsum, digit, i
    integer :: sum8
    real(dp) :: want(14), got(14)
    open (newunit=unit, file=file, status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 'cannot open the TLE table'
    nparse = 0; nerr = 0; nsum = 0
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      call split(line, f)
      if (trim(f(1)) == 'tle_checksum') then
        call orbit_tle_checksum(trim(f(3)), sum8, st)
        read (f(4), *) digit
        nsum = nsum + 1
        if (st /= 0 .or. sum8 /= digit) call fail('checksum '//trim(f(3)))
        cycle
      end if
      call orbit_parse_tle(trim(f(3)), trim(f(4)), t, st)
      if (trim(f(2)) /= '-') then
        nerr = nerr + 1
        if (st == 0 .or. orbit_error_kind(st) /= orbit_invalid_input) call fail('expected error '//trim(f(2)))
        cycle
      end if
      if (st /= 0) then
        call fail('parse failed')
        cycle
      end if
      nparse = nparse + 1
      do i = 1, 14
        read (f(4 + i), *) want(i)
      end do
      got = [real(t%satnum, dp), real(t%epoch_year, dp), t%epoch_day, t%ndot, t%nddot, t%bstar, &
             t%eccentricity, t%inclination, t%raan, t%arg_perigee, t%mean_anomaly, t%mean_motion, &
             real(t%rev_number, dp), real(t%element_number, dp)]
      do i = 1, 14
        if (abs(got(i) - want(i)) > 4.0e-16_dp * abs(want(i))) call fail('field '//trim(f(3)))
      end do
    end do
    close (unit)
    print '(a,i0,a,i0,a,i0)', 'tle rows ', nparse, ', error rows ', nerr, ', checksum rows ', nsum
    if (nparse < 80 .or. nerr < 20 .or. nsum < 40) call fail('too few TLE rows')
  end subroutine replay_tle

  subroutine replay_sgp4(file)
    character(len=*), intent(in) :: file
    character(len=8192) :: line
    character(len=512) :: f(24)
    type(orbit_tle) :: t
    type(orbit_sgp4) :: model
    type(orbit_state) :: s
    integer :: unit, st, n, i
    real(dp) :: v(16)
    open (newunit=unit, file=file, status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 'cannot open the SGP4 table'
    n = 0
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      call split(line, f)
      if (trim(f(1)) /= 'sgp4_propagate') cycle
      call orbit_parse_tle(sample1, sample2, t, st)
      if (st /= 0) call fail('sample TLE')
      read (f(3), *) t%satnum
      do i = 1, 16
        read (f(3 + i), *) v(i)
      end do
      t%inclination = v(1); t%raan = v(2); t%eccentricity = v(3) * 1.0e-7_dp
      t%arg_perigee = v(4); t%mean_anomaly = v(5); t%mean_motion = v(6); t%bstar = v(7)
      call orbit_sgp4_init(t, orbit_wgs72, model, st)
      if (st /= 0) then
        call fail('init '//trim(f(3)))
        cycle
      end if
      call orbit_sgp4_propagate(model, v(8), s, st)
      if (st /= 0) then
        call fail('propagate '//trim(f(3)))
        cycle
      end if
      n = n + 1
      do i = 1, 3
        if (abs(s%r(i) - v(8 + i)) > v(15)) call fail('position '//trim(f(3)))
        if (abs(s%v(i) - v(11 + i)) > v(16)) call fail('velocity '//trim(f(3)))
      end do
    end do
    close (unit)
    print '(a,i0)', 'sgp4 vectors ', n
    if (n <= 100) call fail('too few SGP4 vectors')
  end subroutine replay_sgp4

  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    nfail = nfail + 1
    if (nfail <= 20) print '(a)', 'FAIL '//msg
  end subroutine fail

  subroutine split(text, parts)
    character(len=*), intent(in) :: text
    character(len=*), intent(out) :: parts(:)
    integer :: p, q, n
    parts = ''
    p = 1
    n = 0
    do while (n < size(parts))
      q = index(text(p:), char(9))
      n = n + 1
      if (q == 0) then
        parts(n) = text(p:len_trim(text))
        exit
      end if
      parts(n) = text(p:p + q - 2)
      p = p + q
    end do
  end subroutine split

end program test_tle_sgp4
