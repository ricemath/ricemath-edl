! Types, errors and settings of the ricemath_edl Fortran package.
! The functions of the C library are in ricemath_edl_generated; use the module ricemath_edl.
module ricemath_edl_base
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer, parameter, public :: dp = c_double

  !> A number with its standard deviation.
  type, bind(c), public :: measured
    real(c_double) :: value
    real(c_double) :: std_dev
  end type measured

  !> A result with its standard deviation and a warning (0 none, 1 near limit, 2 outside calibration).
  type, public :: uncertain
    real(dp) :: value = 0.0_dp
    real(dp) :: std_dev = 0.0_dp
    integer :: warning_kind = 0
    character(len=:), allocatable :: warning_input
  end type uncertain

  type, bind(c), public :: c_uncertain
    real(c_double) :: value
    real(c_double) :: std_dev
    integer(c_int32_t) :: warning_kind
    type(c_ptr) :: warning_input
    integer(c_size_t) :: warning_input_len
  end type c_uncertain

  type, bind(c), public :: c_detail
    integer(c_int32_t) :: kind
    type(c_ptr) :: argument
    integer(c_size_t) :: argument_len
    type(c_ptr) :: reason
    integer(c_size_t) :: reason_len
    integer(c_int32_t) :: line
    integer(c_int32_t) :: start
    integer(c_int32_t) :: end
  end type c_detail

  type, bind(c) :: c_info
    type(c_ptr) :: key
    integer(c_size_t) :: key_len
    type(c_ptr) :: unit
    integer(c_size_t) :: unit_len
    type(c_ptr) :: citation
    integer(c_size_t) :: citation_len
    type(c_ptr) :: locator
    integer(c_size_t) :: locator_len
    type(c_ptr) :: text
    integer(c_size_t) :: text_len
    integer(c_int32_t) :: exact
  end type c_info

  !> A block of settings. A block that was never initialised stands for the defaults.
  type, public :: settings_t
    integer(c_int64_t), allocatable :: buf(:)
  contains
    procedure :: validate => settings_validate
    procedure :: init => settings_init
    procedure :: set => settings_set
    procedure :: set_fraction => settings_set_fraction
    procedure :: set_named => settings_set_named
    procedure :: get => settings_get
    procedure :: apply_yaml => settings_apply_yaml
    procedure :: apply_env_text => settings_apply_env_text
    procedure :: apply_file => settings_apply_file
    procedure :: apply_env => settings_apply_env
    procedure :: yaml => settings_yaml
    procedure :: describe => settings_describe
    procedure :: fingerprint => settings_fingerprint
  end type settings_t

  type(settings_t), save, target :: the_default

  interface
    function c_size() bind(c, name='rm_edl_settings_size') result(r)
      import :: c_size_t
      integer(c_size_t) :: r
    end function c_size
  end interface

  public :: finish, to_uncertain, settings_c_ptr, kind_name, set_default, default_settings
  public :: c_text, edl_error, new_detail, no_key

contains

  !> Name of a status of the C library.
  function kind_name(st) result(r)
    integer(c_int32_t), intent(in) :: st
    character(len=:), allocatable :: r
    select case (st)
    case (1); r = 'NullPointer'
    case (2); r = 'Internal'
    case (3); r = 'BadArgument'
    case (4); r = 'LengthMismatch'
    case (10); r = 'OutOfRange'
    case (11); r = 'NotFinite'
    case (12); r = 'BadSetting'
    case (20); r = 'BadStdDev'
    case (21); r = 'BadCorrelation'
    case (22); r = 'Unavailable'
    case (30); r = 'UnknownKey'
    case (31); r = 'UnknownSet'
    case (32); r = 'BadNumber'
    case (33); r = 'OutOfRange'
    case (34); r = 'NegativeStdDev'
    case (35); r = 'BadSyntax'
    case (36); r = 'TooDeep'
    case (37); r = 'DuplicateKey'
    case (38); r = 'DuplicateSection'
    case (39); r = 'NotSupported'
    case default; r = 'Status'
    end select
  end function kind_name

  function new_detail() result(d)
    type(c_detail) :: d
    d = c_detail(0_c_int32_t, c_null_ptr, 0_c_size_t, c_null_ptr, 0_c_size_t, 0_c_int32_t, 0_c_int32_t, 0_c_int32_t)
  end function new_detail

  !> Report that a function needs a calibration key.
  subroutine no_key(stat, errmsg)
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    if (present(stat)) stat = 31
    if (present(errmsg)) errmsg = 'UnknownSet: a calibration key is required (key calibration)'
    if (.not. present(stat)) error stop 'ricemath_edl: UnknownSet: a calibration key is required'
  end subroutine no_key

  !> Copy a text of the C library.
  function c_text(p, n) result(r)
    type(c_ptr), intent(in) :: p
    integer(c_size_t), intent(in) :: n
    character(len=:), allocatable :: r
    character(kind=c_char), pointer :: chars(:)
    integer :: i
    if (.not. c_associated(p) .or. n == 0_c_size_t) then
      r = ''
      return
    end if
    call c_f_pointer(p, chars, [int(n)])
    allocate (character(len=int(n)) :: r)
    do i = 1, int(n)
      r(i:i) = chars(i)
    end do
  end function c_text

  !> Make the message of an error: Kind: reason (key argument), with the line of a config text.
  function edl_error(st, det) result(r)
    integer(c_int32_t), intent(in) :: st
    type(c_detail), intent(in) :: det
    character(len=:), allocatable :: r
    character(len=16) :: num
    r = kind_name(st)
    if (st == 10_c_int32_t .or. st == 33_c_int32_t) r = 'OutOfRange'
    r = r // ': ' // c_text(det%reason, det%reason_len)
    if (det%argument_len > 0_c_size_t) r = r // ' (key ' // c_text(det%argument, det%argument_len) // ')'
    if (det%line > 0_c_int32_t) then
      write (num, '(i0)') det%line
      r = 'line ' // trim(num) // ': ' // r
    end if
  end function edl_error

  !> Report a status: set stat and errmsg when given, stop the program when they are not.
  subroutine finish(st, det, stat, errmsg)
    integer(c_int32_t), intent(in) :: st
    type(c_detail), intent(in) :: det
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    if (present(stat)) stat = int(st)
    if (st == 0_c_int32_t) return
    if (present(errmsg)) errmsg = edl_error(st, det)
    if (.not. present(stat)) error stop 'ricemath_edl: ' // edl_error(st, det)
  end subroutine finish

  function to_uncertain(c) result(r)
    type(c_uncertain), intent(in) :: c
    type(uncertain) :: r
    r%value = c%value
    r%std_dev = c%std_dev
    r%warning_kind = int(c%warning_kind)
    r%warning_input = c_text(c%warning_input, c%warning_input_len)
  end function to_uncertain

  ! --- settings ------------------------------------------------------------------------

  !> Validate this settings block, or the active defaults for an uninitialised block.
  subroutine settings_validate(self, stat, errmsg)
    class(settings_t), intent(in), target :: self
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    type(c_ptr) :: ptr
    type(c_detail) :: det
    integer(c_int32_t) :: st
    interface
      function c_validate(settings, detail) bind(c, name='rm_edl_settings_validate') result(r)
        import :: c_ptr, c_detail, c_int32_t
        type(c_ptr), value :: settings
        type(c_detail), intent(inout) :: detail
        integer(c_int32_t) :: r
      end function c_validate
    end interface
    ptr = settings_c_ptr()
    if (allocated(self%buf)) ptr = c_loc(self%buf)
    det = new_detail()
    st = c_validate(ptr, det)
    call finish(st, det, stat, errmsg)
  end subroutine settings_validate

  subroutine settings_init(self, stat, errmsg)
    class(settings_t), intent(inout) :: self
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    type(c_detail) :: det
    integer(c_int32_t) :: st
    interface
      function c_default(out, detail) bind(c, name='rm_edl_settings_default') result(r)
        import :: c_int32_t, c_detail, c_int64_t
        integer(c_int64_t), intent(out) :: out(*)
        type(c_detail), intent(inout) :: detail
        integer(c_int32_t) :: r
      end function c_default
    end interface
    if (allocated(self%buf)) deallocate (self%buf)
    allocate (self%buf((int(c_size(), kind=c_int64_t) + 7_c_int64_t) / 8_c_int64_t))
    st = c_default(self%buf, det)
    call finish(st, det, stat, errmsg)
  end subroutine settings_init

  !> The pointer of a block for the C library: the defaults when the block was not initialised.
  function settings_c_ptr(s) result(p)
    type(settings_t), intent(in), target, optional :: s
    type(c_ptr) :: p
    if (present(s)) then
      if (allocated(s%buf)) then
        p = c_loc(s%buf)
        return
      end if
    end if
    if (.not. allocated(the_default%buf)) call the_default%init()
    p = c_loc(the_default%buf)
  end function settings_c_ptr

  subroutine set_default(s)
    type(settings_t), intent(in) :: s
    if (.not. allocated(s%buf)) then
      call the_default%init()
    else
      the_default%buf = s%buf
    end if
  end subroutine set_default

  function default_settings() result(s)
    type(settings_t) :: s
    if (.not. allocated(the_default%buf)) call the_default%init()
    s%buf = the_default%buf
  end function default_settings

  function buf_of(self) result(b)
    class(settings_t), intent(in) :: self
    integer(c_int64_t), allocatable :: b(:)
    if (allocated(self%buf)) then
      b = self%buf
    else
      if (.not. allocated(the_default%buf)) call the_default%init()
      b = the_default%buf
    end if
  end function buf_of

  subroutine ensure(self)
    class(settings_t), intent(inout) :: self
    if (.not. allocated(self%buf)) call self%init()
  end subroutine ensure

  subroutine settings_set(self, key, value, std_dev, stat, errmsg)
    class(settings_t), intent(inout), target :: self
    character(len=*), intent(in) :: key
    real(dp), intent(in) :: value
    real(dp), intent(in), optional :: std_dev
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    type(c_detail) :: det
    real(dp) :: sd
    interface
      function c_set(s, k, kl, v, e, detail) bind(c, name='rm_edl_settings_set') result(r)
        import :: c_int32_t, c_detail, c_int64_t, c_char, c_size_t, c_double
        integer(c_int64_t), intent(inout) :: s(*)
        character(kind=c_char), intent(in) :: k(*)
        integer(c_size_t), value :: kl
        real(c_double), value :: v, e
        type(c_detail), intent(inout) :: detail
        integer(c_int32_t) :: r
      end function c_set
    end interface
    call ensure(self)
    sd = 0.0_dp
    if (present(std_dev)) sd = std_dev
    call finish(c_set(self%buf, key, len(key, c_size_t), value, sd, det), det, stat, errmsg)
  end subroutine settings_set

  subroutine settings_set_fraction(self, key, num, den, stat, errmsg)
    class(settings_t), intent(inout) :: self
    character(len=*), intent(in) :: key
    integer(c_int64_t), intent(in) :: num, den
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    type(c_detail) :: det
    interface
      function c_set(s, k, kl, n, d, detail) bind(c, name='rm_edl_settings_set_fraction') result(r)
        import :: c_int32_t, c_detail, c_int64_t, c_char, c_size_t
        integer(c_int64_t), intent(inout) :: s(*)
        character(kind=c_char), intent(in) :: k(*)
        integer(c_size_t), value :: kl
        integer(c_int64_t), value :: n, d
        type(c_detail), intent(inout) :: detail
        integer(c_int32_t) :: r
      end function c_set
    end interface
    call ensure(self)
    call finish(c_set(self%buf, key, len(key, c_size_t), num, den, det), det, stat, errmsg)
  end subroutine settings_set_fraction

  subroutine settings_set_named(self, key, set_key, stat, errmsg)
    class(settings_t), intent(inout) :: self
    character(len=*), intent(in) :: key, set_key
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    type(c_detail) :: det
    interface
      function c_set(s, k, kl, n, nl, detail) bind(c, name='rm_edl_settings_set_named') result(r)
        import :: c_int32_t, c_detail, c_int64_t, c_char, c_size_t
        integer(c_int64_t), intent(inout) :: s(*)
        character(kind=c_char), intent(in) :: k(*)
        integer(c_size_t), value :: kl
        character(kind=c_char), intent(in) :: n(*)
        integer(c_size_t), value :: nl
        type(c_detail), intent(inout) :: detail
        integer(c_int32_t) :: r
      end function c_set
    end interface
    call ensure(self)
    call finish(c_set(self%buf, key, len(key, c_size_t), set_key, len(set_key, c_size_t), det), &
                det, stat, errmsg)
  end subroutine settings_set_named

  !> The value and the standard deviation of a key.
  function settings_get(self, key, stat, errmsg) result(r)
    class(settings_t), intent(in) :: self
    character(len=*), intent(in) :: key
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    type(measured) :: r
    type(c_detail) :: det
    integer(c_int64_t), allocatable :: cb(:)
    interface
      function c_get(s, k, kl, out, detail) bind(c, name='rm_edl_settings_get') result(r)
        import :: c_int32_t, c_detail, c_int64_t, c_char, c_size_t, measured
        integer(c_int64_t), intent(in) :: s(*)
        character(kind=c_char), intent(in) :: k(*)
        integer(c_size_t), value :: kl
        type(measured), intent(out) :: out
        type(c_detail), intent(inout) :: detail
        integer(c_int32_t) :: r
      end function c_get
    end interface
    r = measured(0.0_dp, 0.0_dp)
    cb = buf_of(self)
    call finish(c_get(cb, key, len(key, c_size_t), r, det), det, stat, errmsg)
  end function settings_get

  function apply_text(self, name, text, stat, errmsg) result(n)
    class(settings_t), intent(inout) :: self
    character(len=*), intent(in) :: name, text
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer :: n
    type(c_detail) :: det
    integer(c_size_t) :: applied
    integer(c_int32_t) :: st
    interface
      function c_yaml(s, t, tl, ap, detail) bind(c, name='rm_edl_settings_apply_yaml') result(r)
        import :: c_int32_t, c_detail, c_int64_t, c_char, c_size_t
        integer(c_int64_t), intent(inout) :: s(*)
        character(kind=c_char), intent(in) :: t(*)
        integer(c_size_t), value :: tl
        integer(c_size_t), intent(out) :: ap
        type(c_detail), intent(inout) :: detail
        integer(c_int32_t) :: r
      end function c_yaml
      function c_env(s, t, tl, ap, detail) bind(c, name='rm_edl_settings_apply_env_text') result(r)
        import :: c_int32_t, c_detail, c_int64_t, c_char, c_size_t
        integer(c_int64_t), intent(inout) :: s(*)
        character(kind=c_char), intent(in) :: t(*)
        integer(c_size_t), value :: tl
        integer(c_size_t), intent(out) :: ap
        type(c_detail), intent(inout) :: detail
        integer(c_int32_t) :: r
      end function c_env
    end interface
    call ensure(self)
    applied = 0_c_size_t
    if (name == 'yaml') then
      st = c_yaml(self%buf, text, len(text, c_size_t), applied, det)
    else
      st = c_env(self%buf, text, len(text, c_size_t), applied, det)
    end if
    n = int(applied)
    call finish(st, det, stat, errmsg)
  end function apply_text

  !> Apply YAML text; the result is the number of values that it set.
  function settings_apply_yaml(self, text, stat, errmsg) result(n)
    class(settings_t), intent(inout) :: self
    character(len=*), intent(in) :: text
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer :: n
    n = apply_text(self, 'yaml', text, stat, errmsg)
  end function settings_apply_yaml

  !> Apply the text of a .env file; the result is the number of values that it set.
  function settings_apply_env_text(self, text, stat, errmsg) result(n)
    class(settings_t), intent(inout) :: self
    character(len=*), intent(in) :: text
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer :: n
    n = apply_text(self, 'env', text, stat, errmsg)
  end function settings_apply_env_text

  !> Read a YAML file and apply it.
  function settings_apply_file(self, path, stat, errmsg) result(n)
    class(settings_t), intent(inout) :: self
    character(len=*), intent(in) :: path
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer :: n
    character(len=:), allocatable :: text
    integer :: unit, ios, size
    n = 0
    open (newunit=unit, file=path, access='stream', form='unformatted', status='old', &
          action='read', iostat=ios)
    if (ios == 0) then
      inquire (unit=unit, size=size)
      allocate (character(len=size) :: text)
      read (unit, iostat=ios) text
      close (unit)
    end if
    if (ios /= 0) then
      if (present(stat)) stat = 3
      if (present(errmsg)) errmsg = 'BadArgument: cannot read the file ' // path
      if (.not. present(stat)) error stop 'ricemath_edl: cannot read the file ' // path
      return
    end if
    n = apply_text(self, 'yaml', text, stat, errmsg)
  end function settings_apply_file

  !> Apply the variables RICEMATH_EDL_<KEY> and RICEMATH_EDL_<KEY>_SD of the environment, one for each
  !> key of the library. A `.` of a key is written `__`. The result is the number of values set.
  function settings_apply_env(self, stat, errmsg) result(n)
    class(settings_t), intent(inout) :: self
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    integer :: n
    integer(c_size_t) :: count, i
    type(c_info) :: info
    type(c_detail) :: det
    character(len=:), allocatable :: key, name, value
    integer :: j, length, status, v
    integer(c_int32_t) :: st, applied
    interface
      function c_count() bind(c, name='rm_edl_settings_info_count') result(r)
        import :: c_size_t
        integer(c_size_t) :: r
      end function c_count
      function c_info_get(i, out, detail) bind(c, name='rm_edl_settings_info') result(r)
        import :: c_int32_t, c_detail, c_size_t, c_info
        integer(c_size_t), value :: i
        type(c_info), intent(out) :: out
        type(c_detail), intent(inout) :: detail
        integer(c_int32_t) :: r
      end function c_info_get
      function c_var(s, nm, nl, val, vl, ap, detail) bind(c, name='rm_edl_settings_apply_env_var') result(r)
        import :: c_int32_t, c_detail, c_int64_t, c_char, c_size_t
        integer(c_int64_t), intent(inout) :: s(*)
        character(kind=c_char), intent(in) :: nm(*)
        integer(c_size_t), value :: nl
        character(kind=c_char), intent(in) :: val(*)
        integer(c_size_t), value :: vl
        integer(c_int32_t), intent(out) :: ap
        type(c_detail), intent(inout) :: detail
        integer(c_int32_t) :: r
      end function c_var
    end interface
    call ensure(self)
    n = 0
    if (present(stat)) stat = 0
    count = c_count()
    do i = 0_c_size_t, count - 1_c_size_t
      if (c_info_get(i, info, det) /= 0_c_int32_t) cycle
      key = c_text(info%key, info%key_len)
      name = 'RICEMATH_EDL_'
      do j = 1, len(key)
        select case (key(j:j))
        case ('.'); name = name // '__'
        case ('a':'z'); name = name // achar(iachar(key(j:j)) - 32)
        case default; name = name // key(j:j)
        end select
      end do
      do v = 1, 2
        if (v == 2) name = name // '_SD'
        call get_environment_variable(name, length=length, status=status)
        if (status /= 0) cycle
        allocate (character(len=length) :: value)
        call get_environment_variable(name, value=value, status=status)
        if (status == 0) then
          st = c_var(self%buf, name, len(name, c_size_t), value, len(value, c_size_t), applied, det)
          if (st /= 0_c_int32_t) then
            call finish(st, det, stat, errmsg)
            return
          end if
          n = n + int(applied)
        end if
        deallocate (value)
      end do
    end do
  end function settings_apply_env

  !> The settings as YAML text.
  function settings_yaml(self, stat, errmsg) result(r)
    class(settings_t), intent(in) :: self
    integer, intent(out), optional :: stat
    character(len=*), intent(inout), optional :: errmsg
    character(len=:), allocatable :: r
    integer(c_int64_t), allocatable :: cb(:)
    type(c_detail) :: det
    integer(c_size_t) :: needed, needed2, cap
    character(kind=c_char), allocatable :: buf(:)
    integer(c_int32_t) :: st
    integer :: i
    interface
      function c_yaml(s, b, cap, needed, detail) bind(c, name='rm_edl_settings_yaml') result(r)
        import :: c_int32_t, c_detail, c_int64_t, c_char, c_size_t
        integer(c_int64_t), intent(in) :: s(*)
        character(kind=c_char), intent(out) :: b(*)
        integer(c_size_t), value :: cap
        integer(c_size_t), intent(out) :: needed
        type(c_detail), intent(inout) :: detail
        integer(c_int32_t) :: r
      end function c_yaml
    end interface
    r = ''
    cb = buf_of(self)
    allocate (buf(1))
    st = c_yaml(cb, buf, 0_c_size_t, needed, det)
    if (st /= 0_c_int32_t) then
      call finish(st, det, stat, errmsg)
      return
    end if
    deallocate (buf)
    allocate (buf(int(needed) + 1))
    cap = needed + 1_c_size_t
    st = c_yaml(cb, buf, cap, needed2, det)
    call finish(st, det, stat, errmsg)
    if (st /= 0_c_int32_t) return
    r = repeat(" ", int(needed2))
    do i = 1, int(needed2)
      r(i:i) = buf(i)
    end do
  end function settings_yaml

  !> One text with each key, value, standard deviation, unit and citation.
  function settings_describe(self) result(r)
    class(settings_t), intent(in) :: self
    character(len=:), allocatable :: r
    integer(c_int64_t), allocatable :: cb(:)
    type(c_info) :: info
    type(c_detail) :: det
    type(measured) :: m
    integer(c_size_t) :: i
    character(len=64) :: num
    character(len=:), allocatable :: key
    integer :: st
    interface
      function c_count() bind(c, name='rm_edl_settings_info_count') result(r)
        import :: c_size_t
        integer(c_size_t) :: r
      end function c_count
      function c_info_get(i, out, detail) bind(c, name='rm_edl_settings_info') result(r)
        import :: c_int32_t, c_detail, c_size_t, c_info
        integer(c_size_t), value :: i
        type(c_info), intent(out) :: out
        type(c_detail), intent(inout) :: detail
        integer(c_int32_t) :: r
      end function c_info_get
    end interface
    cb = buf_of(self)
    r = ''
    do i = 0_c_size_t, c_count() - 1_c_size_t
      if (c_info_get(i, info, det) /= 0_c_int32_t) cycle
      key = c_text(info%key, info%key_len)
      m = self%get(key, stat=st)
      if (st == 0) then
        write (num, '(es24.16)') m%value
        r = r // key // ' = ' // trim(adjustl(num))
        if (m%std_dev > 0.0_dp) then
          write (num, '(es24.16)') m%std_dev
          r = r // ' +- ' // trim(adjustl(num))
        end if
      else
        r = r // key // ' = (a set)'
      end if
      r = r // '  [' // c_text(info%unit, info%unit_len) // ']' // new_line('a') // '    citation: ' // &
          c_text(info%citation, info%citation_len) // new_line('a')
    end do
  end function settings_describe

  function settings_fingerprint(self) result(r)
    class(settings_t), intent(in) :: self
    integer(c_int64_t) :: r
    integer(c_int64_t), allocatable :: cb(:)
    type(c_detail) :: det
    integer(c_int32_t) :: st
    interface
      function c_fp(s, out, detail) bind(c, name='rm_edl_settings_fingerprint') result(r)
        import :: c_int32_t, c_detail, c_int64_t
        integer(c_int64_t), intent(in) :: s(*)
        integer(c_int64_t), intent(out) :: out
        type(c_detail), intent(inout) :: detail
        integer(c_int32_t) :: r
      end function c_fp
    end interface
    cb = buf_of(self)
    st = c_fp(cb, r, det)
    call finish(st, det)
  end function settings_fingerprint

end module ricemath_edl_base
