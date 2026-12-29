use strict;
use warnings;
use Math::RiceMath::Edl qw(descent_rate canopy_diameter);

printf "descent rate %.4f m/s\n", descent_rate(100, 9.80665, 1.225, 40);
my $u = descent_rate(100, 9.80665, 1.225, 40, {std_dev => [1, 0, 0, 0]});
printf "with uncertainty %.4f +- %.4f m/s\n", $u->value, $u->std_dev;
my $s = Math::RiceMath::Edl::Settings->new;
$s->set('standard_gravity', 9.81, 0.01);
my ($g, $sd) = $s->get('standard_gravity');
print "standard_gravity $g +- $sd\n";
eval { canopy_diameter(-1, 1.5); 1 } or printf "error %s: %s\n", $@->kind, $@->argument;
