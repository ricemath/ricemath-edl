! Replay the reference rows of tests/data/*.tsv (the data of the Rust, Python and JavaScript tests).
program test_replay
  use ricemath_edl
  use replay_dispatch
  use tsv_util
  implicit none
  character(len=*), parameter :: files(4) = [character(len=16) :: 'entry_dynamics', 'heating', 'parachute', 'plasma']
  integer :: f, i, j, count, skipped, failures, st, batch_count, batch_st
  type(str_t), allocatable :: lines(:), cols(:), xs(:)
  real(dp), allocatable :: x(:)
  character(len=:), allocatable :: text, name, key
  complex(dp) :: got
  real(dp) :: want, g, batch_value, changed(1), scalar_changed
  type(settings_t) :: custom
  type(measured) :: setting
  batch_count = 0
  failures = 0
  count = 0
  skipped = 0
  do f = 1, size(files)
    text = read_file('../tests/data/' // trim(files(f)) // '.tsv')
    lines = split(text, new_line('a'))
    do i = 1, size(lines)
      if (len(lines(i)%s) == 0) cycle
      if (lines(i)%s(1:1) == '#') cycle
      cols = split(lines(i)%s, achar(9))
      if (size(cols) < 3) cycle
      name = cols(1)%s
      if (name(1:min(8, len(name))) == 'setting_' .or. name(1:min(6, len(name))) == 'check_' .or. &
          name == 'drift_cov') cycle
      key = ''
      select case (name)
      case ('convective_mars'); name = 'convective_heat_flux'; key = 'sutton_graves_mars'
      case ('convective_air'); name = 'convective_heat_flux'; key = 'tr_r376_air'
      case ('convective_enthalpy_air'); name = 'convective_heat_flux_enthalpy'; key = 'tr_r376_air'
      case ('fay_riddell'); name = 'fay_riddell_heat_flux'
      case ('venus_low', 'venus_high'); name = 'radiative_heat_flux_venus'
      case ('plasma_refractive_index_re', 'plasma_refractive_index_im'); name = 'plasma_refractive_index'
      end select
      xs = split(cols(2)%s, ',')
      allocate (x(size(xs)))
      do j = 1, size(xs)
        x(j) = to_real(xs(j)%s)
      end do
      want = to_real(cols(3)%s)
      if (len(key) > 0) then
        got = call_plain(name, x, key, st)
      else
        got = call_plain(name, x, stat=st)
      end if
      batch_value = call_batch(name, x, key, batch_st)
      if (batch_st /= -1) then
        batch_count = batch_count + 1
        call check_batch_edges(name, x, key, want)
        if (name == 'convective_heat_flux') then
          call convective_heat_flux_batch([x(1)], [x(2)], [x(3)], changed, calibration='unknown_set', stat=batch_st)
          if (batch_st == 0) error stop 'batch unknown calibration accepted'
          batch_st = 0
        else if (name == 'plasma_frequency' .or. name == 'plasma_attenuation_db_per_m') then
          call custom%init()
          setting = custom%get('constants.electron_mass')
          call custom%set('constants.electron_mass', 2 * setting%value)
          if (name == 'plasma_frequency') then
            call plasma_frequency_batch([x(1)], changed, settings=custom, stat=batch_st)
            scalar_changed = plasma_frequency(x(1), settings=custom)
          else
            call plasma_attenuation_db_per_m_batch([x(1)], [x(2)], [x(3)], changed, settings=custom, stat=batch_st)
            scalar_changed = plasma_attenuation_db_per_m(x(1), x(2), x(3), settings=custom)
          end if
          if (batch_st /= 0) error stop 'batch custom settings status'
          if (abs(changed(1) - scalar_changed) > abs(scalar_changed) * 1.0e-12_dp) then
            error stop 'batch custom settings result'
          end if
        end if
        if (batch_st /= 0 .or. abs(batch_value - want) > abs(want) * 1.0e-12_dp + 1.0e-300_dp) then
          failures = failures + 1
          print '(2a)', 'FAIL batch ', name
        end if
      end if
      deallocate (x)
      if (st /= 0) then
        skipped = skipped + 1
        cycle
      end if
      g = real(got, dp)
      if (cols(1)%s == 'plasma_refractive_index_im') g = aimag(got)
      count = count + 1
      if (abs(g - want) > abs(want) * 1.0e-12_dp + 1.0e-300_dp) then
        failures = failures + 1
        print '(2a,2es24.16)', 'FAIL ', cols(1)%s, g, want
      end if
    end do
  end do
  print '(a,i0,a,i0,a)', 'test_replay: ', count, ' rows replayed, ', skipped, ' rows not replayed'
  print '(a,i0)', 'batch rows replayed: ', batch_count
  if (batch_count /= 21) error stop 'test_replay: missing batch rows'
  if (count <= 30) error stop 'test_replay: too few rows replayed'
  if (failures > 0) error stop 'test_replay: failed'
end program test_replay
