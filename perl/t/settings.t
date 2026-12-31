use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Local::Data         qw(config_cases);
use Math::RiceMath::Edl qw(plasma_frequency default_settings set_default);

subtest 'repository config cases' => sub {
    plan skip_all => 'repository spec fixtures are not in the CPAN archive'
      if !-d Local::Data::root() . '/spec';
    my @cases = config_cases();
    cmp_ok(scalar @cases, '>', 40, 'the file has the cases');
    for my $case (@cases) {
        my ($id, $form, $text, $expect, $checks) = @{$case};
        my $s      = Math::RiceMath::Edl::Settings->new;
        my $before = $s->yaml;
        my @words  = split / /, $expect;
        my $method = $form eq 'yaml' ? 'apply_yaml' : 'apply_env_text';
        if ($words[0] eq 'ok') {
            is($s->$method($text), $words[1], "$id: count");
        } else {
            my $ok = eval { $s->$method($text); 1 };
            my $e  = $@;
            ok(!$ok && ref $e && $e->isa('Math::RiceMath::Edl::Error'), "$id: error object") or next;
            is($e->kind, $words[1], "$id: kind");
            is($e->line, $words[2], "$id: line");
            ok(length $e->reason, "$id: reason");
            is($s->yaml, $before, "$id: settings unchanged");
        }
        for my $check (grep { length } split /;/, $checks) {
            my ($key,   $rest) = split /=/, $check;
            my ($value, $sd)   = split / /, $rest;
            my @got = $s->get($key);
            is_deeply(\@got, [$value + 0, $sd + 0], "$id: $key");
        }
    }

};

# the calls of python/: defaults, copy, fingerprint, yaml, fraction, named set
my $a = Math::RiceMath::Edl::Settings->new;
my $b = $a->copy;
is($a->fingerprint, $b->fingerprint, 'a copy has the fingerprint of the original');
$b->set('constants.speed_of_light', 3e8);
isnt($a->fingerprint, $b->fingerprint, 'a change changes the fingerprint');
is(scalar $a->get('constants.speed_of_light'), 299792458, 'the default is not changed by the copy');
my $c = Math::RiceMath::Edl::Settings->new;
$c->apply_yaml($b->yaml);
is($c->fingerprint, $b->fingerprint, 'yaml text gives the same settings');
$b->set('constants.speed_of_light', 3e8, 5);
is($b->std_dev('constants.speed_of_light'), 5, 'standard deviation');
$b->set_fraction('constants.speed_of_light', 1, 4);
is(scalar $b->get('constants.speed_of_light'), 0.25, 'fraction');
eval { $b->set_fraction('constants.speed_of_light', 1, 0) };
isa_ok($@, 'Math::RiceMath::Edl::Error', 'zero denominator');
eval { $b->set('constants.gravity', 1) };
is($@->kind,     'UnknownKey',        'unknown key: kind');
is($@->argument, 'constants.gravity', 'unknown key: argument');
eval { $b->set_named('constants', 'no_such_set') };
is($@->kind, 'UnknownSet', 'unknown set');
ok($a->validate, 'default settings are valid');

# a function uses the settings argument and the default
my $s = Math::RiceMath::Edl::Settings->new;
$s->set('vacuum_permittivity', 9e-12);
my $base = plasma_frequency(1e16);
isnt(plasma_frequency(1e16, {settings => $s}), $base, 'settings argument changes the result');
is(plasma_frequency(1e16, {settings => default_settings()}), $base, 'the default object is used');
my $old = default_settings();
set_default($s);
is(plasma_frequency(1e16), plasma_frequency(1e16, {settings => $s}), 'set_default');
set_default($old);
eval { set_default('x') };
like($@, qr/set_default needs/, 'set_default checks its argument');

# environment variables
my $env = Math::RiceMath::Edl::Settings->from_env({RICEMATH_EDL_CONSTANTS__SPEED_OF_LIGHT => '4e8', OTHER => 'x'});
is(scalar $env->get('constants.speed_of_light'), 4e8, 'RICEMATH_EDL_ variable');
eval { Math::RiceMath::Edl::Settings->from_env({RICEMATH_EDL_NO_SUCH => '1'}) };
is($@->kind,     'UnknownKey',           'unknown variable');
is($@->argument, 'RICEMATH_EDL_NO_SUCH', 'unknown variable: name');

# a file, and where a value came from
use File::Temp qw(tempdir);
my $dir  = tempdir(CLEANUP => 1);
my $file = "$dir/ricemath.yml";
open my $fh, '>', $file or die $!;
print {$fh} "edl:\n  constants.speed_of_light: 3e8\n";
close $fh or die $!;
my $f = Math::RiceMath::Edl::Settings->from_file($file);
is(scalar $f->get('constants.speed_of_light'), 3e8, 'file');
my $rows = $f->describe(1);
like($rows->{'constants.speed_of_light'}{origin}, qr/^file \Q$file\E/, 'origin: file');
is($rows->{vacuum_permittivity}{origin}, 'default', 'origin: default');
$f->set('vacuum_permittivity', 1e-11);
is($f->describe(1)->{vacuum_permittivity}{origin}, 'program', 'origin: program');
like($f->describe, qr/constants\.speed_of_light = 300000000  \[[^\]]*\]  from file/, 'describe text');
open $fh, '>', $file or die $!;
print {$fh} "edl:\n  constants.gravity: 1\n";
close $fh or die $!;
eval { Math::RiceMath::Edl::Settings->from_file($file) };
like("$@", qr/\Q$file\E:2: UnknownKey/, 'a wrong file names the file and the line');

done_testing;
