! Replays tests/data/three_body.tsv (read in place) with the tolerance of tests/three_body_covariance.rs
! and checks one invalid input for each of the twelve three-body and covariance functions.
program test_three_body
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_orbit
  implicit none
  character(len=256) :: path
  character(len=8192) :: line
  character(len=512) :: f(12)
  integer :: ios, unit, rows, nfail, nf, st
  logical :: header
  real(dp) :: a(8), got, oracle, scale, bound

  nfail = 0; rows = 0; header = .true.
  call get_environment_variable('RICEMATH_DATA', path, status=ios)
  if (ios /= 0) path = '../tests/data'
  open(newunit=unit, file=trim(path)//'/three_body.tsv', status='old', action='read', iostat=ios)
  if (ios /= 0) error stop 'cannot open three_body.tsv'
  do
    read(unit, '(A)', iostat=ios) line
    if (ios /= 0) exit
    if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
    if (header) then
      header = .false.; cycle
    end if
    call split(line, f, nf)
    if (nf /= 12) then
      call fail('malformed row: ' // trim(line)); cycle
    end if
    call numbers(f(3:10), a)
    rows = rows + 1
    read(f(11), *) oracle; read(f(12), *) scale
    call evaluate(trim(f(1)), trim(f(2)), a, oracle, scale, got, bound, st)
    if (st /= 0) then
      call fail('unexpected error: ' // trim(line))
    else if (abs(got - oracle) > 64.0_dp * epsilon(1.0_dp) * bound) then
      call fail('value differs: ' // trim(line))
    end if
  end do
  close(unit)
  if (rows <= 500) call fail('row count')
  call invalid_inputs()
  if (nfail > 0) error stop 'three-body replay failed'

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

  subroutine numbers(cells, values)
    character(len=*), intent(in) :: cells(:); real(dp), intent(out) :: values(:)
    integer :: i, count
    values = 0.0_dp; count = 0
    do i = 1, size(cells)
      if (trim(cells(i)) == '-') cycle
      count = count + 1
      read(cells(i), *) values(count)
    end do
  end subroutine numbers

  function sample_covariance() result(p)
    real(dp) :: p(36)
    integer :: i
    real(dp), parameter :: d(6) = [1.0e-6_dp, 2.0e-6_dp, 1.5e-6_dp, 1.0e-12_dp, 3.0e-12_dp, 2.0e-12_dp]
    p = 0.0_dp
    do i = 0, 5
      p(7 * i + 1) = d(i + 1)
    end do
    p(4) = 3.0e-10_dp; p(19) = 3.0e-10_dp
    p(11) = -5.0e-10_dp; p(29) = -5.0e-10_dp
  end function sample_covariance

  subroutine evaluate(name, variant, v, oracle, scale, value, bound, status)
    character(len=*), intent(in) :: name, variant; real(dp), intent(in) :: v(8), oracle, scale
    real(dp), intent(out) :: value, bound; integer, intent(out) :: status
    real(dp) :: m(36), p(36); type(orbit_state) :: s, o; type(orbit_lagrange) :: l
    type(orbit_vector) :: acc; real(dp) :: pt(3), zero(3)
    integer :: i, j
    value = 0.0_dp; bound = max(abs(oracle), 1.0_dp); zero = 0.0_dp; p = sample_covariance()
    i = iachar(variant(1:1)) - 48; j = iachar(variant(2:2)) - 48
    s%r = v(1:3); s%v = v(4:6)
    select case (name)
    case ('lagrange_points')
      call orbit_lagrange_points(v(1), l, status); if (status == 0) value = point(l, j)
    case ('jacobi_constant')
      if (variant(1:1) == 'L') then
        call orbit_lagrange_points(v(1), l, status)
        if (status /= 0) return
        pt = triple(l, j)
        call orbit_jacobi_constant(pt, zero, v(1), value, status)
      else
        call orbit_jacobi_constant(v(1:3), v(4:6), v(7), value, status)
      end if
    case ('cr3bp_acceleration')
      call orbit_cr3bp_acceleration(v(1:3), v(4:6), v(7), acc, status); if (status == 0) value = acc%v(i + 1)
    case ('state_transition_matrix')
      call orbit_state_transition_matrix(s, v(7), v(8), m, status)
      if (status == 0) value = m(6 * i + j + 1)
      bound = scale
    case ('cr3bp_mass_ratio')
      call orbit_cr3bp_mass_ratio(v(1), v(2), value, status); bound = abs(oracle)
    case ('cr3bp_angular_rate')
      call orbit_cr3bp_angular_rate(v(1), v(2), value, status); bound = abs(oracle)
    case ('cr3bp_to_si', 'cr3bp_from_si')
      if (name == 'cr3bp_to_si') then
        call orbit_cr3bp_to_si(s, v(7), v(8), o, status)
      else
        call orbit_cr3bp_from_si(s, v(7), v(8), o, status)
      end if
      if (status == 0) value = merge(o%r(i + 1), o%v(i - 2), i < 3)
      bound = abs(oracle)
    case ('cr3bp_time_to_si')
      call orbit_cr3bp_time_to_si(v(1), v(2), value, status); bound = abs(oracle)
    case ('cr3bp_time_from_si')
      call orbit_cr3bp_time_from_si(v(1), v(2), value, status); bound = abs(oracle)
    case ('propagate_covariance')
      call orbit_propagate_covariance(s, p, v(7), v(8), m, status)
      if (status == 0) value = m(6 * i + j + 1)
      bound = scale
    case ('propagate_covariance_with_noise')
      call orbit_propagate_covariance_with_noise(s, p, p, v(7), v(8), m, status)
      if (status == 0) value = m(6 * i + j + 1)
      bound = scale
    case default
      status = -1
    end select
  end subroutine evaluate

  function triple(l, k) result(t)
    type(orbit_lagrange), intent(in) :: l; integer, intent(in) :: k; real(dp) :: t(3)
    select case (k)
    case (1); t = l%l1
    case (2); t = l%l2
    case (3); t = l%l3
    case (4); t = l%l4
    case default; t = l%l5
    end select
  end function triple

  function point(l, k) result(x)
    type(orbit_lagrange), intent(in) :: l; integer, intent(in) :: k; real(dp) :: x
    real(dp) :: t(3)
    t = triple(l, k); x = t(1)
  end function point

  subroutine invalid_inputs()
    real(dp) :: x, m(36), p(36), r(3), z(3), nan
    type(orbit_state) :: s, o, zero_r
    type(orbit_lagrange) :: l
    type(orbit_vector) :: acc
    integer :: st
    nan = ieee_value(nan, ieee_quiet_nan)
    r = [0.2_dp, 0.1_dp, 0.0_dp]; z = 0.0_dp; p = sample_covariance()
    s%r = [1.2_dp, 0.1_dp, -0.3_dp]; s%v = [-0.2_dp, 0.7_dp, 0.3_dp]
    zero_r%r = 0.0_dp; zero_r%v = [0.0_dp, 1.0_dp, 0.0_dp]
    ! Given an input that breaks the limits of a function, when the call runs, then the status is an invalid input.
    call orbit_cr3bp_mass_ratio(1.0_dp, 2.0_dp, x, st); call expect_invalid('cr3bp_mass_ratio', st)
    call orbit_cr3bp_angular_rate(0.0_dp, 1.0_dp, x, st); call expect_invalid('cr3bp_angular_rate', st)
    call orbit_cr3bp_time_to_si(nan, 1.0_dp, x, st); call expect_invalid('cr3bp_time_to_si', st)
    call orbit_cr3bp_time_from_si(1.0_dp, 0.0_dp, x, st); call expect_invalid('cr3bp_time_from_si', st)
    call orbit_lagrange_points(0.51_dp, l, st); call expect_invalid('lagrange_points', st)
    call orbit_cr3bp_to_si(s, 0.0_dp, 1.0_dp, o, st); call expect_invalid('cr3bp_to_si', st)
    call orbit_cr3bp_from_si(s, nan, 1.0_dp, o, st); call expect_invalid('cr3bp_from_si', st)
    call orbit_cr3bp_acceleration(r, z, 0.0_dp, acc, st); call expect_invalid('cr3bp_acceleration', st)
    call orbit_jacobi_constant([-0.1_dp, 0.0_dp, 0.0_dp], z, 0.1_dp, x, st); call expect_invalid('jacobi_constant', st)
    call orbit_state_transition_matrix(zero_r, 1.0_dp, 1.0_dp, m, st); call expect_invalid('state_transition_matrix', st)
    p(5) = 3.0e-7_dp
    call orbit_propagate_covariance(s, p, 3.0_dp, 1.0_dp, m, st); call expect_invalid('propagate_covariance', st)
    p = sample_covariance(); p(15) = -1.0_dp
    call orbit_propagate_covariance_with_noise(s, sample_covariance(), p, 3.0_dp, 1.0_dp, m, st)
    call expect_invalid('propagate_covariance_with_noise', st)
    ! Given the single precision call, when the mass ratio is out of range, then the status is an invalid input.
    block
      real(sp) :: y
      call orbit_cr3bp_mass_ratio(1.0_sp, 2.0_sp, y, st); call expect_invalid('cr3bp_mass_ratio f32', st)
    end block
  end subroutine invalid_inputs

  subroutine expect_invalid(name, status)
    character(len=*), intent(in) :: name; integer, intent(in) :: status
    if (status == 0) then
      call fail('no error: ' // name)
    else if (orbit_error_kind(status) /= orbit_invalid_input) then
      call fail('wrong error kind: ' // name)
    end if
  end subroutine expect_invalid

end program test_three_body
