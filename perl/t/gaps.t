use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Local::Data         qw(root);
use JSON::PP            qw(decode_json);
use Math::RiceMath::Edl qw(:all);

# Given the missing C functions, when loading Perl, then each wrapper is callable.
for my $name (
    qw(ballistic_entry_speed_batch convective_heat_flux_batch
    canopy_diameter_batch descent_rate_batch drag_area_for_rate_batch filling_time_batch
    plasma_attenuation_db_per_m_batch plasma_frequency_batch mixture_coefficient
    landing_ellipse wind_drift within_deployment_limits is_blacked_out)
  )
{
    ok(Math::RiceMath::Edl->can($name), "$name is callable");
}

my $max_relative_error = 0;

sub close_to {
    my ($got, $want, $label) = @_;
    my $relative = abs($got - $want) / (abs($want) || 1);
    $max_relative_error = $relative if $relative > $max_relative_error;
    ok(abs($got - $want) <= abs($want) * 1e-12 + 1e-300, $label)
      or diag "got $got expected $want";
    return;
}

subtest 'Given generated fixtures, when calling Perl, then C results replay' => sub {
    my $file = root() . '/tests/data/perl_gaps.json';
    BAIL_OUT('generated Perl replay fixture is missing') if -d root() . '/tests/data' && !-f $file;
    plan skip_all => 'repository replay data is not in the CPAN archive' if !-f $file;
    open my $fh, '<', $file or die "cannot read $file: $!";
    my $data = decode_json(do { local $/ = undef; <$fh> });
    close $fh or die "cannot close $file: $!";
    my %group;
    for my $row (@{$data->{batches}}) {
        my $key = $row->{name} . ($row->{options}{calibration} // q{});
        push @{$group{$key}}, $row;
    }
    my $settings = Math::RiceMath::Edl::Settings->new;
    for my $rows (values %group) {
        my $name   = $rows->[0]{name} . '_batch';
        my $fn     = Math::RiceMath::Edl->can($name);
        my @arrays = map {
            my $i = $_;
            [map { $_->{inputs}[$i] } @{$rows}]
        } 0 .. $#{$rows->[0]{inputs}};
        my %options = %{$rows->[0]{options}};
        $options{settings} = $settings if $name =~ /^plasma_/;
        my $got = $fn->(@arrays, \%options);
        is(scalar @{$got}, scalar @{$rows}, "$name length");
        for my $i (0 .. $#{$rows}) {
            close_to($got->[$i], $rows->[$i]{value}, "$name row $i");
        }
        is_deeply($fn->((map { [] } @arrays), \%options), [], "$name empty");
        my @bad = map { [@{$_}] } @arrays;
        $bad[0][-1] = 'nan';
        eval { $fn->(@bad, \%options) };
        isa_ok($@, 'Math::RiceMath::Edl::Error', "$name invalid element");
        is($@->bad_index,  $#{$rows},              "$name zero based bad index");
        is($arrays[0][-1], $rows->[-1]{inputs}[0], "$name inputs unchanged");

        if (@arrays > 1) {
            pop @{$bad[0]};
            eval { $fn->(@bad, \%options) };
            is($@->kind, 'LengthMismatch', "$name unequal lengths");
        }
        eval { $fn->(@arrays, {nope => 1}) };
        like($@, qr/unknown option/, "$name unknown option");
    }
    my $mix = $data->{mixture};
    my $m   = mixture_coefficient($mix->{keys}, $mix->{fractions});
    close_to($m->value,   $mix->{values}[0], 'mixture value');
    close_to($m->std_dev, $mix->{values}[1], 'mixture standard deviation');
    my $w    = wind_drift(@{$data->{wind}{inputs}});
    my @wind = qw(east_m north_m time_s);
    close_to($w->{$wind[$_]}, $data->{wind}{values}[$_], "wind $wind[$_]") for 0 .. $#wind;
    my $e       = landing_ellipse($data->{ellipse}{covariance}, $data->{ellipse}{k});
    my @ellipse = qw(major_m minor_m angle_rad share_inside);
    close_to($e->{$ellipse[$_]}, $data->{ellipse}{values}[$_], "ellipse $ellipse[$_]") for 0 .. $#ellipse;
    my @limit_names = qw(mach_min mach_max dynamic_pressure_min_pa dynamic_pressure_max_pa);
    my %limits;
    @limits{@limit_names} = @{$data->{limits}{values}};

    for my $case (@{$data->{limits}{checks}}) {
        my $got = within_deployment_limits(@{$case->{inputs}}, \%limits);
        is_deeply([@{$got}{qw(mach_min mach_max dynamic_pressure_min dynamic_pressure_max all)}],
            $case->{flags}, 'deployment flags including inclusive boundaries');
    }
    for my $case (@{$data->{blackout}}) {
        is(is_blacked_out(@{$case->{inputs}}),                          $case->{flag}, 'blackout default settings');
        is(is_blacked_out(@{$case->{inputs}}, {settings => $settings}), $case->{flag}, 'blackout settings C entry');
    }
    $settings->set_fraction(@{$data->{settings_fraction}});
    my $case = $data->{blackout}[0];
    isnt(is_blacked_out(@{$case->{inputs}}, {settings => $settings}), $case->{flag}, 'blackout uses changed settings');
    my ($density) = grep { $_->{name} eq 'plasma_frequency' } @{$data->{batches}};
    close_to(
        plasma_frequency_batch([$density->{inputs}[0]], {settings => $settings})->[0],
        plasma_frequency($density->{inputs}[0], {settings => $settings}),
        'batch uses changed settings'
    );
    my $saved_default = default_settings();
    set_default($settings);
    is(
        is_blacked_out(@{$case->{inputs}}),
        is_blacked_out(@{$case->{inputs}}, {settings => $settings}),
        'blackout uses package defaults'
    );
    set_default($saved_default);
    my $invalid = $data->{invalid};
    eval { mixture_coefficient($invalid->{unknown_keys}, $invalid->{unit_fraction}) };
    is($@->kind, 'UnknownSet', 'unknown mixture calibration');
    eval { mixture_coefficient([], []) };
    isa_ok($@, 'Math::RiceMath::Edl::Error', 'empty mixture rejected');
    eval { mixture_coefficient($mix->{keys}, $invalid->{unit_fraction}) };
    like($@, qr/equal lengths/, 'mixture unequal lengths');
    eval { landing_ellipse($invalid->{short_covariance}, $invalid->{scale}) };
    like($@, qr/two by two/, 'ellipse shape checked');
    eval { landing_ellipse($invalid->{bad_covariance}, $invalid->{scale}) };
    isa_ok($@, 'Math::RiceMath::Edl::Error', 'invalid covariance');
    eval { within_deployment_limits($invalid->{pressure}, $invalid->{pressure}, {}) };
    like($@, qr/four range fields/, 'missing deployment limit');
    eval { within_deployment_limits($invalid->{mach}, $invalid->{pressure}, \%limits) };
    isa_ok($@, 'Math::RiceMath::Edl::Error', 'nonfinite deployment input');
    eval { is_blacked_out($invalid->{negative_density}, $invalid->{frequency}) };
    isa_ok($@, 'Math::RiceMath::Edl::Error', 'invalid blackout input');
    eval { is_blacked_out($invalid->{negative_density}, $invalid->{frequency}, {settings => $settings}) };
    isa_ok($@, 'Math::RiceMath::Edl::Error', 'invalid blackout input with settings');
    diag "maximum relative replay error: $max_relative_error";
};
done_testing;
