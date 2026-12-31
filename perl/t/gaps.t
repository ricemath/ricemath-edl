use strict;
use warnings;
use Test::More;
use Math::RiceMath::Edl ();

# Given the missing C functions, when loading Perl, then each wrapper is callable.
for my $name (qw(ballistic_entry_speed_batch convective_heat_flux_batch
    canopy_diameter_batch descent_rate_batch drag_area_for_rate_batch filling_time_batch
    plasma_attenuation_db_per_m_batch plasma_frequency_batch mixture_coefficient
    landing_ellipse wind_drift within_deployment_limits is_blacked_out)) {
    ok(Math::RiceMath::Edl->can($name), "$name is callable");
}
done_testing;
