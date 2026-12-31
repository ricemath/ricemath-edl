use strict;
use warnings;
use Test::More;
use File::Temp qw(tempfile);
use Math::RiceMath::Edl ();

my ($fh, $path) = tempfile(UNLINK => 1);
close $fh or die $!;
{
    local $ENV{MATH_RICEMATH_EDL_LIB} = $path;
    local *FFI::CheckLib::find_lib = sub { die "system search must follow explicit path" };
    is(Math::RiceMath::Edl::_library(), $path, explicit
