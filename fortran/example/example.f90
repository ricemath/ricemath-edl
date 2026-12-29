! The example of the user page: a descent rate, a plain call and a call with uncertainty.
program example
  use ricemath_edl
  implicit none
  type(uncertain) :: u
  real(dp) :: rate
  integer :: st
  character(len=200) :: msg
  rate = descent_rate(100.0_dp, 9.80665_dp, 1.225_dp, 40.0_dp)
  print '(a,f8.3,a)', 'descent rate: ', rate, ' m/s'
  u = descent_rate(measured(100.0_dp, 1.0_dp), measured(9.80665_dp, 0.0_dp), measured(1.225_dp, 0.01_dp), &
                   measured(40.0_dp, 2.0_dp))
  print '(a,f8.3,a,f8.3,a)', 'with uncertainty: ', u%value, ' +- ', u%std_dev, ' m/s'
  rate = descent_rate(-1.0_dp, 9.80665_dp, 1.225_dp, 40.0_dp, stat=st, errmsg=msg)
  print '(a,i0)', 'status of a wrong input: ', st
  print '(a)', trim(msg)
end program example
