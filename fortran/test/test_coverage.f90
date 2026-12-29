! Each function of capi/include/ricemath_edl.h has a binding in the Fortran sources, or is named open below.
program test_coverage
  use tsv_util
  implicit none
  character(len=*), parameter :: open_list = ' ' // &
    'rm_edl_settings_validate rm_edl_settings_align rm_edl_heating_mixture_coefficient ' // &
    'rm_edl_parachute_within_deployment_limits rm_edl_parachute_wind_drift rm_edl_parachute_landing_ellipse ' // &
    'rm_edl_entry_ballistic_entry_speed_batch rm_edl_heating_convective_heat_flux_batch ' // &
    'rm_edl_parachute_canopy_diameter_batch rm_edl_parachute_descent_rate_batch ' // &
    'rm_edl_parachute_drag_area_for_rate_batch rm_edl_parachute_filling_time_batch ' // &
    'rm_edl_plasma_plasma_attenuation_db_per_m_batch rm_edl_plasma_plasma_frequency_batch '
  type(str_t), allocatable :: lines(:)
  character(len=:), allocatable :: header, sources, name
  integer :: i, a, b, found, missing, open_count, uforms
  header = read_file('../capi/include/ricemath_edl.h')
  sources = read_file('src/ricemath_edl_base.f90') // read_file('src/ricemath_edl_generated.f90') // &
            read_file('src/ricemath_edl.f90')
  lines = split(header, new_line('a'))
  found = 0
  missing = 0
  open_count = 0
  uforms = 0
  do i = 1, size(lines)
    if (.not. (starts(lines(i)%s, 'int32_t rm_edl_') .or. starts(lines(i)%s, 'size_t rm_edl_'))) cycle
    a = index(lines(i)%s, 'rm_edl_')
    b = index(lines(i)%s, '(')
    name = lines(i)%s(a:b - 1)
    if (index(sources, "name='" // name // "'") > 0) then
      found = found + 1
      if (len(name) > 2) then
        if (name(len(name) - 1:) == '_u') uforms = uforms + 1
      end if
    else if (index(open_list, ' ' // name // ' ') > 0) then
      open_count = open_count + 1
    else
      missing = missing + 1
      print '(2a)', 'NOT BOUND: ', name
    end if
  end do
  if (found == 0) error stop 'test_coverage: no function found in the C header'
  if (uforms == 0) error stop 'test_coverage: no uncertain form found'
  if (missing > 0) error stop 'test_coverage: a function has no binding'
  print '(a,i0,a,i0,a)', 'test_coverage: ', found, ' functions bound, ', open_count, ' named open'
contains
  logical function starts(t, p)
    character(len=*), intent(in) :: t, p
    starts = len(t) >= len(p)
    if (starts) starts = t(1:len(p)) == p
  end function starts
end program test_coverage
