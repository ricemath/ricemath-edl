! Replay record-valued calls from the shared oracle data, with invalid-shape checks.
program test_records
  use ricemath_edl
  use tsv_util
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  implicit none
  type(str_t), allocatable :: rows(:), cols(:), groups(:), parts(:), expected(:)
  type(measured) :: mix
  type(wind_drift_t) :: drift
  type(landing_ellipse_t) :: ellipse
  type(deployment_limits) :: limits
  type(limit_check) :: check
  real(dp) :: layers(3, 4), want(7), cov(2, 2), nan, fractions(2)
  integer :: i, j, k, st, cases
  character(len=200) :: msg
  cases = 0
  nan = ieee_value(0.0_dp, ieee_quiet_nan)
  rows = split(read_file('../tests/data/plain_api.tsv'), new_line('a'))
  do i = 1, size(rows)
    cols = split(rows(i)%s, achar(9))
    if (index(cols(1)%s, 'mixture_coefficient(') /= 1) cycle
    parts = split(cols(1)%s, ',')
    fractions(1) = to_real(parts(2)%s(:index(parts(2)%s, ')') - 1))
    fractions(2) = to_real(parts(4)%s(:index(parts(4)%s, ')') - 1))
    mix = mixture_coefficient([character(len=16) :: 'tr_r376_co2', 'tr_r376_n2'], fractions, stat=st)
    call require(st == 0, 'mixture status')
    j = index(cols(2)%s, 'value: ') + len('value: ')
    k = index(cols(2)%s(j:), ',') + j - 1
    call close(mix%value, to_real(cols(2)%s(j:k - 1)), 'mixture replay')
    call close(mix%std_dev, 0.0_dp, 'exact mixture')
    cases = cases + 1
  end do
  rows = split(read_file('../tests/data/parachute.tsv'), new_line('a'))
  do i = 1, size(rows)
    cols = split(rows(i)%s, achar(9))
    if (cols(1)%s == 'drift_cov') then
      groups = split(cols(2)%s, '|')
      do j = 1, 4
        parts = split(groups(j)%s, ';')
        do k = 1, 3
          layers(k, j) = to_real(parts(k)%s)
        end do
      end do
      expected = split(cols(3)%s, ',')
      do j = 1, 7
        want(j) = to_real(expected(j)%s)
      end do
      drift = wind_drift(layers(:, 1), layers(:, 2), layers(:, 3), layers(:, 4), stat=st)
      call require(st == 0, 'drift status')
      call close(drift%east_m, want(1), 'east replay')
      call close(drift%north_m, want(2), 'north replay')
      call close(drift%time_s, want(3), 'time replay')
      ! Use replayed layer values for inclusive bounds and each independent rejection.
      limits = deployment_limits(1.0_dp, layers(1, 2), 1.0_dp, layers(1, 1))
      check = within_deployment_limits(limits%mach_max, limits%dynamic_pressure_max_pa, limits, stat=st)
      call require(st == 0 .and. check%all == 1, 'inclusive upper limits')
      check = within_deployment_limits(limits%mach_min, limits%dynamic_pressure_min_pa, limits, stat=st)
      call require(st == 0 .and. check%all == 1, 'inclusive lower limits')
      check = within_deployment_limits(0.0_dp, 0.0_dp, limits, stat=st)
      call require(st == 0 .and. check%all == 0, 'below limits')
      call require(check%mach_min == 0 .and. check%mach_max == 1, 'Mach lower flag')
      call require(check%dynamic_pressure_min == 0 .and. check%dynamic_pressure_max == 1, 'pressure lower flag')
      check = within_deployment_limits(2 * limits%mach_max, 2 * limits%dynamic_pressure_max_pa, limits, stat=st)
      call require(st == 0 .and. check%all == 0, 'above limits')
      call require(check%mach_min == 1 .and. check%mach_max == 0, 'Mach upper flag')
      call require(check%dynamic_pressure_min == 1 .and. check%dynamic_pressure_max == 0, 'pressure upper flag')
      check = within_deployment_limits(nan, 0.0_dp, limits, stat=st, errmsg=msg)
      call require(st /= 0 .and. len_trim(msg) > 0, 'NaN limits input')
      limits%mach_min = 2 * limits%mach_max
      check = within_deployment_limits(0.0_dp, 0.0_dp, limits, stat=st)
      call require(st /= 0 .and. check%all == 0, 'invalid bounds')
      cases = cases + 2
    else if (cols(1)%s == 'check_share_k1' .or. cols(1)%s == 'check_share_k3') then
      cov = 0.0_dp
      cov(1, 1) = 1.0_dp
      cov(2, 2) = 1.0_dp
      k = 1
      if (cols(1)%s == 'check_share_k3') k = 3
      ellipse = landing_ellipse(cov, real(k, dp), stat=st)
      call require(st == 0, 'ellipse status')
      call close(ellipse%share_inside, to_real(cols(3)%s), 'ellipse share replay')
      call close(ellipse%major_m, real(k, dp), 'circle major')
      call close(ellipse%minor_m, real(k, dp), 'circle minor')
      cases = cases + 1
    end if
  end do
  call require(cases == 5, 'all record replays found')
  mix = mixture_coefficient([character(len=1) :: 'x'], [1.0_dp], stat=st, errmsg=msg)
  call require(st /= 0 .and. len_trim(msg) > 0, 'unknown mixture key')
  mix = mixture_coefficient([character(len=16) :: 'tr_r376_co2'], fractions(1:1), stat=st)
  call require(st /= 0, 'mass fractions sum')
  mix = mixture_coefficient([character(len=16) :: 'tr_r376_co2'], [nan], stat=st)
  call require(st /= 0, 'NaN fraction')
  mix = mixture_coefficient([character(len=16) :: 'tr_r376_co2'], [real(dp) ::], stat=st)
  call require(st == 4, 'mixture shape')
  mix = mixture_coefficient([character(len=1) ::], [real(dp) ::], stat=st)
  call require(st /= 0, 'empty mixture')
  drift = wind_drift(layers(:, 1), layers(1:1, 2), layers(:, 3), layers(:, 4), stat=st)
  call require(st == 4, 'drift shape')
  drift = wind_drift([real(dp) ::], [real(dp) ::], [real(dp) ::], [real(dp) ::], stat=st)
  call require(st /= 0, 'empty drift')
  layers(1, 2) = 0.0_dp
  drift = wind_drift(layers(:, 1), layers(:, 2), layers(:, 3), layers(:, 4), stat=st)
  call require(st /= 0, 'zero descent rate')
  ellipse = landing_ellipse(cov(1:1, :), 1.0_dp, stat=st)
  call require(st == 4, 'covariance shape')
  cov(1, 2) = 1.0_dp
  ellipse = landing_ellipse(cov, 1.0_dp, stat=st)
  call require(st /= 0, 'asymmetric covariance')
  cov(2, 1) = 1.0_dp
  cov(1, 1) = -1.0_dp
  ellipse = landing_ellipse(cov, 1.0_dp, stat=st)
  call require(st /= 0, 'nonpositive covariance')
  cov = 0.0_dp
  cov(1, 1) = 1.0_dp
  cov(2, 2) = 1.0_dp
  ellipse = landing_ellipse(cov, 0.0_dp, stat=st)
  call require(st /= 0, 'zero ellipse scale')
  print '(a,i0)', 'test_records: oracle cases replayed: ', cases
contains
  subroutine require(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what
    if (.not. ok) then
      print '(2a)', 'FAIL ', what
      error stop 'test_records failed'
    end if
  end subroutine
  subroutine close(got, expected, what)
    real(dp), intent(in) :: got, expected
    character(len=*), intent(in) :: what
    call require(abs(got - expected) <= abs(expected) * 1.0e-12_dp + 1.0e-300_dp, what)
  end subroutine
end program test_records
