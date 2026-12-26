! Replays tests/data/three_body.tsv through the Fortran three-body and covariance functions.
! Each row: |y - o| <= 64 eps * bound (the bound of the Rust test); invalid inputs give invalid_input.
program test_three_body
  use, intrinsic :: iso_c_binding
  use ricemath_orbit
  use ricemath_orbit_three_body
  implicit none
  integer, parameter :: nf = 16
  real(dp), parameter :: eps = epsilon(1.0_dp)
  integer :: unit, ios, nrows, nfail, i, st, k, cell, lag
  character(len=4096) :: line
  character(len=256) :: fields(nf), path
  real(dp) :: a(8), y, o, scale, bound, d(6), cov(36)
  type(orbit_state) :: s, so
  type(orbit_matrix6) :: m6, c6
  type(orbit_lagrange) :: lg
  type(orbit_vector) :: vec

  d = [1.0e-6_dp, 2.0e-6_dp, 1.5e-6_dp, 1.0e-12_dp, 3.0e-12_dp, 2.0e-12_dp]
  cov = 0.0_dp
  do i = 1, 6
    cov(7 * (i - 1) + 1) = d(i)
  end do
  cov(4) = 3.0e-10_dp; cov(19) = 3.0e-10_dp; cov(11) = -5.0e-10_dp; cov(26) = -5.0e-10_dp
  c6%m = cov

  call get_environment_variable('RICEMATH_THREE_BODY', path, status=ios)
  if (ios /= 0) path = '../tests/data/three_body.tsv'
  open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
  if (ios /= 0) error stop 'cannot open the three-body table'
  nrows = 0; nfail = 0
  do
    read (unit, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
    call split(line, fields)
    if (trim(fields(1)) == 'function') cycle
    a = 0.0_dp
    do i = 1, 8
      if (trim(fields(2 + i)) /= '-') read (fields(2 + i), *) a(i)
    end do
    read (fields(11), *) o
    read (fields(12), *) scale
    s%r = a(1:3); s%v = a(4:6)
    k = 0; cell = 0; lag = 0
    if (verify(fields(2)(1:1), '0123456789') == 0) read (fields(2)(1:1), *) k
    if (len_trim(fields(2)) > 1) then
      if (verify(fields(2)(2:2), '0123456789') == 0) read (fields(2)(2:2), *) cell
    end if
    cell = 6 * k + cell
    bound = abs(o)
    st = 0; y = 0.0_dp
    select case (trim(fields(1)))
    case ('cr3bp_mass_ratio'); call orbit_cr3bp_mass_ratio(a(1), a(2), y, st)
    case ('cr3bp_angular_rate'); call orbit_cr3bp_angular_rate(a(1), a(2), y, st)
    case ('cr3bp_time_to_si'); call orbit_cr3bp_time_to_si(a(1), a(2), y, st)
    case ('cr3bp_time_from_si'); call orbit_cr3bp_time_from_si(a(1), a(2), y, st)
    case ('lagrange_points')
      call orbit_lagrange_points(a(1), lg, st)
      read (fields(2)(2:2), *) lag
      y = pick(lg, lag, 1)
      bound = max(abs(o), 1.0_dp)
    case ('cr3bp_to_si'); call orbit_cr3bp_to_si(s, a(7), a(8), so, st); y = comp(so, k)
    case ('cr3bp_from_si'); call orbit_cr3bp_from_si(s, a(7), a(8), so, st); y = comp(so, k)
    case ('state_transition_matrix')
      call orbit_state_transition_matrix(s, a(7), a(8), m6, st); y = m6%m(cell + 1); bound = scale
    case ('propagate_covariance')
      call orbit_propagate_covariance(s, c6, a(7), a(8), m6, st); y = m6%m(cell + 1); bound = scale
    case ('propagate_covariance_with_noise')
      call orbit_propagate_covariance_with_noise(s, c6, c6, a(7), a(8), m6, st); y = m6%m(cell + 1); bound = scale
    case ('cr3bp_acceleration')
      call orbit_cr3bp_acceleration(a(1:3), a(4:6), a(7), vec, st); y = vec%v(k + 1)
      bound = max(abs(o), 1.0_dp)
    case ('jacobi_constant')
      bound = max(abs(o), 1.0_dp)
      if (fields(2)(1:1) == 'L') then
        read (fields(2)(2:2), *) lag
        call orbit_lagrange_points(a(1), lg, st)
        s%r = [pick(lg, lag, 1), pick(lg, lag, 2), pick(lg, lag, 3)]
        s%v = 0.0_dp
        call orbit_jacobi_constant(s%r, s%v, a(1), y, st)
      else
        call orbit_jacobi_constant(a(1:3), a(4:6), a(7), y, st)
      end if
    case default
      call fail('unknown function'); cycle
    end select
    nrows = nrows + 1
    if (st /= 0) then
      call fail('unexpected error '//orbit_error_kind_name(st))
    else if (.not. (abs(y - o) <= 64.0_dp * eps * bound)) then
      call fail('got '//num(y)//' oracle '//num(o))
    end if
  end do
  close (unit)
  call invalid_inputs()
  print '(a,i0,a,i0)', 'rows ', nrows, ', failed ', nfail
  if (nrows < 500 .or. nfail > 0) error stop 'three-body replay failed'

contains

  function pick(g, point, c) result(r)
    type(orbit_lagrange), intent(in) :: g; integer, intent(in) :: point, c; real(dp) :: r
    select case (point)
    case (1); r = g%l1(c)
    case (2); r = g%l2(c)
    case (3); r = g%l3(c)
    case (4); r = g%l4(c)
    case default; r = g%l5(c)
    end select
  end function pick

  function comp(t, idx) result(r)
    type(orbit_state), intent(in) :: t; integer, intent(in) :: idx; real(dp) :: r
    if (idx < 3) then
      r = t%r(idx + 1)
    else
      r = t%v(idx - 2)
    end if
  end function comp

  subroutine invalid_inputs()
    real(dp) :: x
    real(sp) :: xs
    type(orbit_error_detail) :: det
    integer :: e
    call orbit_cr3bp_mass_ratio(1.0_dp, 2.0_dp, x, e, det)
    call expect_invalid('cr3bp_mass_ratio', e)
    call orbit_cr3bp_angular_rate(-1.0_dp, 1.0_dp, x, e)
    call expect_invalid('cr3bp_angular_rate', e)
    call orbit_cr3bp_time_to_si(1.0_dp, 0.0_dp, x, e)
    call expect_invalid('cr3bp_time_to_si', e)
    call orbit_cr3bp_time_from_si(1.0_dp, -1.0_dp, x, e)
    call expect_invalid('cr3bp_time_from_si', e)
    call orbit_lagrange_points(0.75_dp, lg, e)
    call expect_invalid('lagrange_points', e)
    s%r = [1.0_dp, 0.0_dp, 0.0_dp]; s%v = [0.0_dp, 1.0_dp, 0.0_dp]
    call orbit_cr3bp_to_si(s, 0.0_dp, 1.0_dp, so, e)
    call expect_invalid('cr3bp_to_si', e)
    call orbit_cr3bp_from_si(s, 1.0_dp, 0.0_dp, so, e)
    call expect_invalid('cr3bp_from_si', e)
    call orbit_state_transition_matrix(s, 1.0_dp, -1.0_dp, m6, e)
    call expect_invalid('state_transition_matrix', e)
    call orbit_propagate_covariance(s, c6, 1.0_dp, -1.0_dp, m6, e)
    call expect_invalid('propagate_covariance', e)
    call orbit_propagate_covariance_with_noise(s, c6, c6, 1.0_dp, -1.0_dp, m6, e)
    call expect_invalid('propagate_covariance_with_noise', e)
    call orbit_cr3bp_acceleration([0.0_dp, 0.0_dp, 0.0_dp], [0.0_dp, 0.0_dp, 0.0_dp], 2.0_dp, vec, e)
    call expect_invalid('cr3bp_acceleration', e)
    call orbit_jacobi_constant([0.0_dp, 0.0_dp, 0.0_dp], [0.0_dp, 0.0_dp, 0.0_dp], 2.0_dp, x, e)
    call expect_invalid('jacobi_constant', e)
    call orbit_cr3bp_mass_ratio(1.0_sp, 1.0_sp, xs, e)
    if (e /= 0 .or. xs /= 0.5_sp) call fail('f32 mass ratio')
    nrows = nrows + 1
  end subroutine invalid_inputs

  subroutine expect_invalid(name, e)
    character(len=*), intent(in) :: name; integer, intent(in) :: e
    if (orbit_error_kind(e) /= orbit_invalid_input) call fail(name//' must be invalid_input')
  end subroutine expect_invalid

  function num(v) result(t)
    real(dp), intent(in) :: v; character(len=32) :: t
    write (t, '(es24.16)') v
  end function num

  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    nfail = nfail + 1
    if (nfail <= 20) print '(a)', 'FAIL '//trim(fields(1))//' '//trim(fields(2))//': '//msg
  end subroutine fail

  subroutine split(text, parts)
    character(len=*), intent(in) :: text; character(len=*), intent(out) :: parts(:)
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
end program test_three_body
