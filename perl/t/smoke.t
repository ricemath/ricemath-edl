use strict;
use warnings;
use Test::More;
use FindBin             qw($Bin);
use Math::RiceMath::Edl ();

# Reuse the existing example and its generated reference output in the archive.
open my $expected, '<', "$Bin/../example/example.expected" or die $!;
my $want = do { local $/ = undef; <$expected> };
close $expected or die $!;
open my $example, '-|', $^X, '-Ilib', "$Bin/../example/example.pl" or die $!;
my $got = do { local $/ = undef; <$example> };
close $example or die 'example failed';
is($got, $want, 'packaged example matches generated reference output');
done_testing;
