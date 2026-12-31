use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Local::Data         qw(header_text);
use Math::RiceMath::Edl ();

plan skip_all => 'repository C header is not in the CPAN archive'
  if !-d Local::Data::root() . '/capi';

# the function names are read from the C header; the test fails when it finds none
my $header = header_text();
my (%u, %p);
while ($header =~ /^int32_t rm_edl_(?:entry|heating|parachute|plasma)_(\w+?)_(u|propagate)\(/mg) {
    ($2 eq 'u' ? \%u : \%p)->{$1} = 1;
}
BAIL_OUT('no function with an uncertain form in the C header') if !%u;
ok(scalar keys %u, 'the header has functions with a _u form');
is_deeply([sort keys %u], [sort keys %p], 'each _u form has a _propagate form');

my %have = map { $_ => 1 } @Math::RiceMath::Edl::Functions::NAMES;
for my $name (sort keys %u) {
    ok($have{$name},                    "$name is in the Perl package");
    ok(Math::RiceMath::Edl->can($name), "$name can be called");
}
for my $name (sort keys %have) {
    ok($u{$name}, "$name has a _u form in the header");
}

# Given every batch and record declaration, when inspecting the generated exports,
# then the package exposes the corresponding Perl call and its C symbol metadata.
my %extra = map { $_ => 1 } @Math::RiceMath::Edl::Functions::EXTRA_NAMES;
for my $name (keys %extra) {
    ok(Math::RiceMath::Edl->can($name), "$name can be called");
}
for my $spec (values %Math::RiceMath::Edl::Functions::BATCH) {
    like($header, qr/\Q$spec->[0]\E\(/, "$spec->[0] exists in C");
}
for my $sym (values %Math::RiceMath::Edl::Functions::SPECIAL,
    $Math::RiceMath::Edl::Functions::BLACKOUT_WITH) {
    like($header, qr/\Q$sym\E\(/, "$sym exists in C");
}

# the settings calls of the C header
for my $call (
    qw(default get set set_fraction set_named apply_yaml apply_env_text apply_env_var yaml fingerprint validate))
{
    like($header, qr/rm_edl_settings_\Q$call\E\(/, "the header has the settings call $call");
}
for my $method (
    qw(new copy from_file from_env apply_yaml apply_env_text apply_file apply_env get set
    set_fraction set_named yaml fingerprint validate describe)
  )
{
    ok(Math::RiceMath::Edl::Settings->can($method), "Settings has $method");
}
for my $name (qw(default_settings set_default load_env_file)) {
    ok(Math::RiceMath::Edl->can($name), "$name exists");
}

done_testing;
