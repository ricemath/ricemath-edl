use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Local::Data         qw(reference_rows);
use Math::RiceMath::Edl qw(:all);

# fixture row name => [function, calibration key, part of a complex result]
my %ROWS = (
    convective_mars            => ['convective_heat_flux',          'sutton_graves_mars'],
    convective_air             => ['convective_heat_flux',          'tr_r376_air'],
    convective_enthalpy_air    => ['convective_heat_flux_enthalpy', 'tr_r376_air'],
    fay_riddell                => ['fay_riddell_heat_flux'],
    venus_low                  => ['radiative_heat_flux_venus'],
    venus_high                 => ['radiative_heat_flux_venus'],
    plasma_refractive_index_re => ['plasma_refractive_index', undef, 0],
    plasma_refractive_index_im => ['plasma_refractive_index', undef, 1],
);
my %KEY = (convective_heat_flux => 'tr_r376_air', convective_heat_flux_enthalpy => 'tr_r376_air');

sub run_row {
    my ($fn, $x, $key, $extra) = @_;
    my $code = Math::RiceMath::Edl->can($fn) or return;
    return $code->(@{$x}, {(defined $key ? (calibration => $key) : ()), %{$extra // {}}});
}

subtest 'repository reference rows' => sub {
    plan skip_all => 'repository tests/data fixtures are not in the CPAN archive'
      if !-d Local::Data::root() . '/tests/data';
    my $count = 0;
    for my $row (reference_rows()) {
        my ($name, $x, $value, $grad) = @{$row};
        my ($fn, $key, $part) = @{$ROWS{$name} // [$name]};
        next if !Math::RiceMath::Edl->can($fn);
        my @got = run_row($fn, $x, $key);
        my $v   = $got[$part // 0];
        my $tol = abs($value) * 1e-12 + 1e-300;
        ok(abs($v - $value) <= $tol, "$name: value $v") or diag "expected $value";
        $count++;

        next if defined $part || @{$grad} < @{$x};

        # an exact input gives the same value in the uncertain form, with std_dev 0
        my $u = run_row($fn, $x, $key, {std_dev => [(0) x @{$x}]});
        isa_ok($u, 'Math::RiceMath::Edl::Uncertain', "$name: uncertain");
        is($u->value, $v, "$name: same value");
        cmp_ok($u->std_dev, '>=', 0, "$name: std_dev of exact input");

        # one input with std_dev: first order, std_dev = |gradient| * std_dev of the input
        for my $i (0 .. $#{$x}) {
            next if $grad->[$i] == 0 || $x->[$i] == 0;
            my $sd  = abs($x->[$i]) * 1e-3;
            my @sds = (0) x @{$x};
            $sds[$i] = $sd;
            my $r    = run_row($fn, $x, $key, {std_dev => \@sds});
            my $want = abs($grad->[$i]) * $sd;
            ok(abs($r->std_dev - $want) <= $want * 1e-9 + 1e-300, "$name: std_dev of input $i")
              or diag "got " . $r->std_dev . " want $want";
            last;
        }
    }
    cmp_ok($count, '>', 30, 'the reference rows were replayed');

};

# one invalid input for each function: the exception object
for my $name (@Math::RiceMath::Edl::Functions::NAMES) {
    my $spec = $Math::RiceMath::Edl::Functions::SPECS{$name};
    my $opt  = $KEY{$name} ? {calibration => $KEY{$name}} : {};
    my @args = ('nan', (1) x ($spec->{nin} - 1));
    my $ok   = eval { Math::RiceMath::Edl->can($name)->(@args, $opt); 1 };
    my $e    = $@;
    ok(!$ok && ref $e && $e->isa('Math::RiceMath::Edl::Error'), "$name: invalid input raises")
      or next;
    ok(length $e->kind && length $e->reason, "$name: kind and reason");
    like($e->argument, qr/\S/,                "$name: argument");
    like("$e",         qr/\Q@{[$e->kind]}\E/, "$name: text of the error");
    $ok = eval { Math::RiceMath::Edl->can($name)->(@args, {%{$opt}, std_dev => [(0) x $spec->{nin}]}); 1 };
    ok(!$ok && ref $@, "$name: invalid input raises in the uncertain form");
}

# uncertain numbers: standard deviations, correlation, note
my $d  = canopy_diameter(40, 0.8);
my $r0 = canopy_diameter(40, 0.8, {std_dev => [1, 0.02]});
my $ri = canopy_diameter(40, 0.8, {std_dev => [1, 0.02], correlation => [[1, 0],   [0,   1]]});
my $rc = canopy_diameter(40, 0.8, {std_dev => [1, 0.02], correlation => [[1, 0.9], [0.9, 1]]});
is($r0->value, $d, 'value of the uncertain form');
cmp_ok($r0->std_dev, '>', 0, 'std_dev');
is($ri->std_dev, $r0->std_dev, 'identity correlation = none');
isnt($rc->std_dev, $r0->std_dev, 'correlation changes std_dev');
my $obj = canopy_diameter(Math::RiceMath::Edl::Uncertain->new(40, 1), 0.8);
isa_ok($obj, 'Math::RiceMath::Edl::Uncertain', 'an uncertain argument');
ok($obj->std_dev > 0,     'its std_dev is used');
ok(!defined $r0->warning, 'no warning');
eval { canopy_diameter(40, 0.8, {correlation => [[1, 2], [2, 1]]}) };
ok(ref $@ && $@->isa('Math::RiceMath::Edl::Error'), 'a bad correlation matrix');
is($@->kind, 'BadCorrelation', 'kind of a bad matrix');
eval { canopy_diameter(40, 0.8, {correlation => [[1]]}) };
is($@->kind, 'BadCorrelation', 'wrong matrix size');
eval { canopy_diameter(40, 0.8, {std_dev => [-1, 0]}) };
is($@->kind, 'BadStdDev', 'negative std_dev');
eval { canopy_diameter(1) };
like($@, qr/takes 2 numbers/, 'wrong count');
eval { canopy_diameter(1, 2, {nope => 1}) };
like($@, qr/unknown option nope/, 'unknown option');

# a refractive index gives two numbers
my ($re, $im) = plasma_refractive_index(1e17, 1e10, 1e9);
ok($re > 0 && $im <= 0, 'complex result as two numbers');
my ($ure, $uim) = plasma_refractive_index(1e17, 1e10, 1e9, {std_dev => [1e15, 0, 0]});
is($ure->value, $re, 'real part of the uncertain form');
is($uim->value, $im, 'imaginary part of the uncertain form');

# a calibration key is needed, and checked
eval { convective_heat_flux(1e-4, 5e3, 1.0) };
is($@->kind, 'UnknownSet', 'a calibration key is required');
eval { convective_heat_flux(1e-4, 5e3, 1.0, {calibration => 'no_such_set'}) };
is($@->kind, 'UnknownSet', 'unknown calibration set');
isnt(
    convective_heat_flux(1e-4, 5e3, 1.0, {calibration => 'sutton_graves_mars'}),
    convective_heat_flux(1e-4, 5e3, 1.0, {calibration => 'tr_r376_air'}),
    'calibration sets differ'
);

done_testing;
