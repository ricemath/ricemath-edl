! Replay spec/config_cases.tsv: the same cases as the Rust, Python and JavaScript tests.
program test_settings
  use ricemath_edl
  use tsv_util
  implicit none
  integer :: i, j, n, st, failures, cases, applied, line
  type(str_t), allocatable :: lines(:), cols(:), exp(:), checks(:), kv(:), vs(:)
  character(len=:), allocatable :: text, yaml
  character(len=300) :: msg
  type(settings_t) :: s, t
  type(measured) :: m
  failures = 0
  cases = 0
  lines = split(read_file('../spec/config_cases.tsv'), new_line('a'))
  do i = 1, size(lines)
    if (len(lines(i)%s) == 0) cycle
    if (lines(i)%s(1:1) == '#') cycle
    cols = split(lines(i)%s, achar(9))
    if (size(cols) < 4) cycle
    cases = cases + 1
    text = unescape(cols(3)%s)
    call s%init()
    msg = ''
    if (cols(2)%s == 'yaml') then
      applied = s%apply_yaml(text, stat=st, errmsg=msg)
    else
      applied = s%apply_env_text(text, stat=st, errmsg=msg)
    end if
    exp = split(cols(4)%s, ' ')
    if (exp(1)%s == 'ok') then
      read (exp(2)%s, *) n
      call check(st == 0 .and. applied == n, cols(1)%s // ': ok count')
    else
      call check(st /= 0, cols(1)%s // ': error expected')
      call check(contains_text(msg, exp(2)%s), cols(1)%s // ': kind ' // exp(2)%s // ' in "' // trim(msg) // '"')
      read (exp(3)%s, *) line
      if (line > 0) call check(contains_text(msg, 'line ' // exp(3)%s), cols(1)%s // ': line')
    end if
    if (size(cols) >= 5) then
      if (len(cols(5)%s) > 0) then
        checks = split(cols(5)%s, ';')
        do j = 1, size(checks)
          kv = split(checks(j)%s, '=')
          vs = split(kv(2)%s, ' ')
          m = s%get(kv(1)%s, stat=st)
          call check(st == 0, cols(1)%s // ': get ' // kv(1)%s)
          call check(close_to(m%value, to_real(vs(1)%s)) .and. close_to(m%std_dev, to_real(vs(2)%s)), &
                     cols(1)%s // ': value of ' // kv(1)%s)
        end do
      end if
    end if
  end do
  call check(cases > 0, 'config_cases.tsv has cases')
  call s%validate(stat=st)
  call check(st == 0, "validate replayed settings")
  ! the calls of the package
  call t%validate(stat=st)
  call check(st == 0, "validate uninitialised defaults")
  call t%init()
  call t%validate(stat=st)
  call check(st == 0, "validate initialised defaults")
  call t%set('constants.speed_of_light', 3.0e8_dp, stat=st)
  call check(st == 0, 'set')
  yaml = t%yaml(stat=st)
  call check(st == 0 .and. contains_text(yaml, 'speed_of_light'), 'yaml')
  call s%init()
  applied = s%apply_yaml(yaml, stat=st)
  call check(st == 0 .and. s%fingerprint() == t%fingerprint(), 'yaml round trip')
  call check(contains_text(t%describe(), 'standard_gravity'), 'describe')
  call set_default(t)
  s = default_settings()
  m = s%get('constants.speed_of_light')
  call check(close_to(m%value, 3.0e8_dp), 'set_default')
  call s%init()
  call set_default(s)
  call t%set('no.such.key', 1.0_dp, stat=st, errmsg=msg)
  call check(st /= 0 .and. contains_text(msg, 'UnknownKey'), 'unknown key')
  if (failures > 0) error stop 'test_settings: failed'
  print '(a,i0,a)', 'test_settings: ', cases, ' cases replayed'
contains
  subroutine check(cond, what)
    logical, intent(in) :: cond
    character(len=*), intent(in) :: what
    if (.not. cond) then
      failures = failures + 1
      print '(2a)', 'FAIL ', what
    end if
  end subroutine check

  function close_to(a, b) result(r)
    real(dp), intent(in) :: a, b
    logical :: r
    r = abs(a - b) <= 1.0e-12_dp * abs(b) + 1.0e-300_dp
  end function close_to

  function unescape(t) result(r)
    character(len=*), intent(in) :: t
    character(len=:), allocatable :: r
    integer :: k
    r = ''
    k = 1
    do while (k <= len(t))
      if (t(k:k) == '\' .and. k < len(t)) then
        select case (t(k + 1:k + 1))
        case ('n'); r = r // new_line('a')
        case ('r'); r = r // achar(13)
        case ('t'); r = r // achar(9)
        case default; r = r // t(k:k + 1)
        end select
        k = k + 2
      else
        r = r // t(k:k)
        k = k + 1
      end if
    end do
  end function unescape
end program test_settings
