! Replays the rows of the repository value tables (values_f32.tsv) through the Fortran module.
! Each row: |y - o| <= k * eps * scale; an error row must give the named error kind.
program test_replay_f32
  use, intrinsic :: iso_c_binding
  use ricemath_orbit
  implicit none
  integer, parameter :: wp = sp
  integer, parameter :: nf = 16
  integer :: unit, ios, nrows, nfail, nerr, nx, i, st
  character(len=8192) :: line
  character(len=256) :: fields(nf), path
  character(len=48) :: fname
  integer :: counts_n
  character(len=48) :: counts_name(64)
  integer :: counts(64)
  real(wp) :: a(8), y
  real(dp) :: o, scale, k, x, dev, bound, unitv
  logical :: found

  counts_n = 0
  call get_environment_variable('RICEMATH_FIXTURES', path, status=ios)
  if (ios /= 0) path = '../tests/fixtures'
  open (newunit=unit, file=trim(path)//'/values_f32.tsv', status='old', action='read', iostat=ios)
  if (ios /= 0) error stop 'cannot open the value table'
  nrows = 0; nfail = 0; nerr = 0; nx = 0
  do
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
    call split(line, fields)
    if (trim(fields(1)) == 'function') cycle
    fname = trim(fields(1))
    do i = 1, 8
      a(i) = 0
      if (trim(fields(2 + i)) /= '-') read (fields(2 + i), *) a(i)
    end do
    call compute(trim(fields(1)), trim(fields(2)), a, y, st, found)
    nrows = nrows + 1
    call count(fname)
    if (.not. found) then
      call fail('unknown function')
      cycle
    end if
    if (trim(fields(11)) /= '-') then
      nerr = nerr + 1
      if (st == 0) then
        call fail('expected '//trim(fields(11))//', got a value')
      else if (index(fields(11), 'NoValue') == 1 .and. orbit_error_kind(st) /= orbit_no_value) then
        call fail('expected NoValue, got '//orbit_error_kind_name(st))
      else if (index(fields(11), 'InvalidInput') == 1 .and. orbit_error_kind(st) /= orbit_invalid_input) then
        call fail('expected InvalidInput, got '//orbit_error_kind_name(st))
      end if
      cycle
    end if
    if (st /= 0) then
      call fail('unexpected error '//orbit_error_kind_name(st))
      cycle
    end if
    read (fields(12), *) o
    read (fields(13), *) scale
    read (fields(14), *) k
    unitv = real(epsilon(1.0_wp), dp) * scale
    bound = k * unitv
    dev = abs(real(y, dp) - o)
    if (.not. (dev <= bound)) call fail('route O: got '//num(real(y, dp))//' oracle '//num(o))
    if (trim(fields(15)) /= '-') then
      read (fields(15), *) x
      nx = nx + 1
      if (.not. (abs(real(y, dp) - x) <= bound + abs(x - o))) call fail('route X: got '//num(real(y, dp)))
    end if
  end do
  close (unit)
  do i = 1, counts_n
    print '(a,a,i0)', trim(counts_name(i)), ' rows ', counts(i)
  end do
  print '(a,i0,a,i0,a,i0,a,i0)', 'rows ', nrows, ', error rows ', nerr, ', x rows ', nx, ', failed ', nfail
  if (nrows == 0 .or. nfail > 0 .or. counts_n < 28) error stop 'replay failed'

contains

  function num(v) result(s)
    real(dp), intent(in) :: v
    character(len=32) :: s
    write (s, '(es24.16)') v
  end function num

  subroutine count(name)
    character(len=*), intent(in) :: name
    integer :: j
    do j = 1, counts_n
      if (trim(counts_name(j)) == name) then
        counts(j) = counts(j) + 1
        return
      end if
    end do
    counts_n = counts_n + 1
    counts_name(counts_n) = name
    counts(counts_n) = 1
  end subroutine count

  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    nfail = nfail + 1
    if (nfail <= 20) print '(a)', 'FAIL '//trim(fields(1))//' '//trim(fields(2))//': '//msg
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

  function pick_state(s, v) result(r)
    type(orbit_state_f32), intent(in) :: s
    character(len=*), intent(in) :: v
    real(wp) :: r
    select case (v)
    case ('r_x'); r = s%r(1)
    case ('r_y'); r = s%r(2)
    case ('r_z'); r = s%r(3)
    case ('v_x'); r = s%v(1)
    case ('v_y'); r = s%v(2)
    case default; r = s%v(3)
    end select
  end function pick_state

  function pick_classical(c, v) result(r)
    type(orbit_classical_f32), intent(in) :: c
    character(len=*), intent(in) :: v
    real(wp) :: r
    select case (v)
    case ('p'); r = c%p
    case ('e'); r = c%e
    case ('i'); r = c%i
    case ('raan'); r = c%raan
    case ('argp'); r = c%argp
    case default; r = c%nu
    end select
  end function pick_classical

  function pick_equinoctial(c, v) result(r)
    type(orbit_equinoctial_f32), intent(in) :: c
    character(len=*), intent(in) :: v
    real(wp) :: r
    select case (v)
    case ('p'); r = c%p
    case ('f'); r = c%f
    case ('g'); r = c%g
    case ('h'); r = c%h
    case ('k'); r = c%k
    case default; r = c%l
    end select
  end function pick_equinoctial

  subroutine compute(fn, v, a, y, st, found)
    character(len=*), intent(in) :: fn, v
    real(wp), intent(in) :: a(8)
    real(wp), intent(out) :: y
    integer, intent(out) :: st
    logical, intent(out) :: found
    type(orbit_state_f32) :: s, s2
    type(orbit_classical_f32) :: c
    type(orbit_equinoctial_f32) :: q
    type(orbit_j2_rates_result_f32) :: j
    type(orbit_hohmann_result_f32) :: h
    type(orbit_bielliptic_result_f32) :: b
    type(orbit_lambert_result_f32) :: l
    integer(c_int32_t) :: status
    integer :: dir
    found = .true.
    y = 0
    status = 0
    select case (fn)
    case ('true_from_eccentric')
      call orbit_true_from_eccentric(a(1), a(2), y, status)
    case ('eccentric_from_true')
      call orbit_eccentric_from_true(a(1), a(2), y, status)
    case ('mean_from_eccentric')
      call orbit_mean_from_eccentric(a(1), a(2), y, status)
    case ('true_from_hyperbolic')
      call orbit_true_from_hyperbolic(a(1), a(2), y, status)
    case ('hyperbolic_from_true')
      call orbit_hyperbolic_from_true(a(1), a(2), y, status)
    case ('mean_from_hyperbolic')
      call orbit_mean_from_hyperbolic(a(1), a(2), y, status)
    case ('eccentric_from_mean')
      call orbit_eccentric_from_mean(a(1), a(2), y, status)
    case ('hyperbolic_from_mean')
      call orbit_hyperbolic_from_mean(a(1), a(2), y, status)
    case ('true_from_mean')
      call orbit_true_from_mean(a(1), a(2), y, status)
    case ('plane_change')
      call orbit_plane_change(a(1), a(2), y, status)
    case ('true_from_parabolic_mean')
      call orbit_true_from_parabolic_mean(a(1), y, status)
    case ('parabolic_mean_from_true')
      call orbit_parabolic_mean_from_true(a(1), y, status)
    case ('stumpff_c2')
      call orbit_stumpff_c2(a(1), y, status)
    case ('stumpff_c3')
      call orbit_stumpff_c3(a(1), y, status)
    case ('combined_plane_change')
      call orbit_combined_plane_change(a(1), a(2), a(3), y, status)
    case ('universal_anomaly')
      call orbit_universal_anomaly(a(1), a(2), a(3), a(4), a(5), y, status)
    case ('sun_synchronous_inclination')
      call orbit_sun_synchronous_inclination(a(1), a(2), a(3), a(4), a(5), a(6), y, status)
    case ('classical_to_state')
      c = orbit_classical_f32(a(1), a(2), a(3), a(4), a(5), a(6))
      call orbit_classical_to_state(c, a(7), s, status)
      y = pick_state(s, v)
    case ('state_to_classical')
      s = orbit_state_f32(a(1:3), a(4:6))
      call orbit_state_to_classical(s, a(7), c, status)
      y = pick_classical(c, v)
    case ('equinoctial_to_state')
      q = orbit_equinoctial_f32(a(1), a(2), a(3), a(4), a(5), a(6))
      call orbit_equinoctial_to_state(q, a(7), s, status)
      y = pick_state(s, v)
    case ('state_to_equinoctial')
      s = orbit_state_f32(a(1:3), a(4:6))
      call orbit_state_to_equinoctial(s, a(7), q, status)
      y = pick_equinoctial(q, v)
    case ('classical_to_equinoctial')
      c = orbit_classical_f32(a(1), a(2), a(3), a(4), a(5), a(6))
      call orbit_classical_to_equinoctial(c, q, status)
      y = pick_equinoctial(q, v)
    case ('equinoctial_to_classical')
      q = orbit_equinoctial_f32(a(1), a(2), a(3), a(4), a(5), a(6))
      call orbit_equinoctial_to_classical(q, c, status)
      y = pick_classical(c, v)
    case ('propagate')
      s = orbit_state_f32(a(1:3), a(4:6))
      call orbit_propagate(s, a(7), a(8), s2, status)
      y = pick_state(s2, v)
    case ('j2_rates')
      call orbit_j2_rates(a(1), a(2), a(3), a(4), a(5), a(6), j, status)
      select case (v)
      case ('raan_dot'); y = j%raan_dot
      case ('argp_dot'); y = j%argp_dot
      case default; y = j%mean_anomaly_dot
      end select
    case ('hohmann')
      call orbit_hohmann(a(1), a(2), a(3), h, status)
      select case (v)
      case ('dv1'); y = h%dv1
      case ('dv2'); y = h%dv2
      case default; y = h%tof
      end select
    case ('bielliptic')
      call orbit_bielliptic(a(1), a(2), a(3), a(4), b, status)
      select case (v)
      case ('dv1'); y = b%dv1
      case ('dv2'); y = b%dv2
      case ('dv3'); y = b%dv3
      case default; y = b%tof
      end select
    case ('lambert')
      dir = orbit_prograde
      if (v(1:5) == 'retro') dir = orbit_retrograde
      call orbit_lambert(a(1:3), a(4:6), a(7), a(8), dir, l, status)
      select case (v(index(v, '/') + 1:))
      case ('v1_x'); y = l%v1(1)
      case ('v1_y'); y = l%v1(2)
      case ('v1_z'); y = l%v1(3)
      case ('v2_x'); y = l%v2(1)
      case ('v2_y'); y = l%v2(2)
      case default; y = l%v2(3)
      end select
    case default
      found = .false.
    end select
    st = status
  end subroutine compute

end program test_replay_f32
