! Replays tests/data/relative.tsv (read in place) with the tolerance of tests/relative.rs, and checks one bad input.
program test_relative
  use, intrinsic :: iso_c_binding
  use ricemath_orbit
  implicit none
  character(len=256) :: path
  character(len=8192) :: line
  character(len=512) :: f(14)
  integer :: ios, unit, rows, errors, nfail, nf, st, want
  logical :: header
  real(dp) :: a(8), got, oracle, scale, k, x
  integer :: na

  nfail = 0; rows = 0; errors = 0; header = .true.
  call get_environment_variable('RICEMATH_DATA', path, status=ios)
  if (ios /= 0) path = '../tests/data'
  open(newunit=unit, file=trim(path)//'/relative.tsv', status='old', action='read', iostat=ios)
  if (ios /= 0) error stop 'cannot open relative.tsv'
  do
    read(unit, '(A)', iostat=ios) line
    if (ios /= 0) exit
    if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
    if (header) then
      header = .false.; cycle
    end if
    call split(line, f, nf)
    if (nf /= 14) then
      call fail('malformed row: ' // trim(line)); cycle
    end if
    na = 0
    call numbers(f(3:10), a, na)
    rows = rows + 1
    if (trim(f(11)) == '-') then
      read(f(12), *) oracle; read(f(13), *) scale; read(f(14), *) k
      call evaluate(trim(f(1)), trim(f(2)), a, got, st)
      if (st /= 0) then
        call fail('unexpected error: ' // trim(line))
      else if (abs(got - oracle) > k * epsilon(1.0_dp) * scale) then
        call fail('value differs: ' // trim(line))
      end if
    else
      errors = errors + 1
      want = orbit_invalid_input
      if (trim(f(11)) == '!') want = orbit_no_value
      call evaluate(trim(f(1)), trim(f(2)), a, got, st)
      if (st == 0) then
        call fail('no error: ' // trim(line))
      else if (orbit_error_kind(st) /= want) then
        call fail('wrong error kind: ' // trim(line))
      end if
    end if
  end do
  close(unit)
  if (rows <= 500 .or. errors <= 10) call fail('row counts')
  ! Given a negative acceleration, when the call runs, then the status is an invalid input.
  call orbit_constant_acceleration_time(1.0_dp, -1.0_dp, x, st)
  if (orbit_error_kind(st) /= orbit_invalid_input) call fail('negative acceleration')
  if (nfail > 0) error stop 'relative replay failed'

contains

  subroutine fail(message)
    character(len=*), intent(in) :: message
    nfail = nfail + 1
    if (nfail <= 10) print '(A)', 'FAIL: ' // message
  end subroutine fail

  subroutine split(text, parts, count)
    character(len=*), intent(in) :: text; character(len=*), intent(out) :: parts(:); integer, intent(out) :: count
    integer :: start, i, n
    parts = ''; count = 1; start = 1; n = len_trim(text)
    do i = 1, n + 1
      if (i == n + 1 .or. text(min(i, n):min(i, n)) == achar(9)) then
        if (i <= n .or. start <= n) then
          if (count <= size(parts)) parts(count) = text(start:i - 1 + merge(1, 0, i == n + 1))
        end if
        count = count + 1; start = i + 1
      end if
    end do
    count = count - 1
  end subroutine split

  subroutine numbers(cells, values, count)
    character(len=*), intent(in) :: cells(:); real(dp), intent(out) :: values(:); integer, intent(out) :: count
    integer :: i
    values = 0.0_dp; count = 0
    do i = 1, size(cells)
      if (trim(cells(i)) == '-') cycle
      count = count + 1
      read(cells(i), *) values(count)
    end do
  end subroutine numbers

  subroutine evaluate(name, variant, v, value, status)
    character(len=*), intent(in) :: name, variant; real(dp), intent(in) :: v(8); real(dp), intent(out) :: value
    integer, intent(out) :: status
    real(dp) :: m(36); type(orbit_state) :: s, o; type(orbit_lambert_result) :: l
    integer :: i, j
    value = 0.0_dp
    i = iachar(variant(1:1)) - 48; j = iachar(variant(2:2)) - 48
    s%r = v(3:5); s%v = v(6:8)
    select case (name)
    case ('cw_state_transition')
      call orbit_cw_state_transition(v(1), v(2), m, status); if (status == 0) value = m(6 * i + j + 1)
    case ('cw_propagate')
      call orbit_cw_propagate(s, v(1), v(2), o, status)
      if (status == 0) value = merge(o%r(i + 1), o%v(i - 2), i < 3)
    case ('cw_two_impulse')
      call orbit_cw_two_impulse(s, v(1), v(2), l, status)
      j = iachar(variant(4:4)) - 48
      if (status == 0) value = merge(l%v1(j + 1), l%v2(j + 1), variant(1:3) == 'dv1')
    case ('hill_drift_per_orbit'); call orbit_hill_drift_per_orbit(v(1), value, status)
    case ('hill_drift_rate'); call orbit_hill_drift_rate(v(1), v(2), value, status)
    case ('edelbaum_delta_v'); call orbit_edelbaum_delta_v(v(1), v(2), v(3), value, status)
    case ('edelbaum_start_yaw'); call orbit_edelbaum_start_yaw(v(1), v(2), v(3), value, status)
    case ('constant_acceleration_time'); call orbit_constant_acceleration_time(v(1), v(2), value, status)
    case ('oberth_excess_speed'); call orbit_oberth_excess_speed(v(1), v(2), v(3), v(4), value, status)
    case ('ground_track_shift'); call orbit_ground_track_shift(v(1), v(2), value, status)
    case ('repeat_ground_track_semi_major_axis')
      call orbit_repeat_ground_track_semi_major_axis(int(v(1), c_int32_t), int(v(2), c_int32_t), v(3), v(4), value, status)
    case default
      status = -1
    end select
  end subroutine evaluate

end program test_relative
