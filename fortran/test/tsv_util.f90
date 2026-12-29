! Small helpers of the tests: read a text file and split a line.
module tsv_util
  implicit none
  type :: str_t
    character(len=:), allocatable :: s
  end type str_t
contains

  function read_file(path) result(text)
    character(len=*), intent(in) :: path
    character(len=:), allocatable :: text
    integer :: unit, ios, size
    open (newunit=unit, file=path, access='stream', form='unformatted', status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 'cannot open ' // path
    inquire (unit=unit, size=size)
    allocate (character(len=size) :: text)
    read (unit) text
    close (unit)
  end function read_file

  !> Split a text at a separator character.
  function split(text, sep) result(parts)
    character(len=*), intent(in) :: text
    character(len=1), intent(in) :: sep
    type(str_t), allocatable :: parts(:)
    integer :: i, start, n
    n = 1
    do i = 1, len(text)
      if (text(i:i) == sep) n = n + 1
    end do
    allocate (parts(n))
    n = 0
    start = 1
    do i = 1, len(text) + 1
      if (i > len(text)) then
        n = n + 1
        parts(n)%s = text(start:len(text))
      else if (text(i:i) == sep) then
        n = n + 1
        parts(n)%s = text(start:i - 1)
        start = i + 1
      end if
    end do
  end function split

  function to_real(text) result(x)
    character(len=*), intent(in) :: text
    double precision :: x
    read (text, *) x
  end function to_real

  function contains_text(text, part) result(r)
    character(len=*), intent(in) :: text, part
    logical :: r
    r = index(text, part) > 0
  end function contains_text
end module tsv_util
