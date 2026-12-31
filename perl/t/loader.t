use strict;
use warnings;
use Test::More;
use File::Temp          qw(tempfile);
use Math::RiceMath::Edl ();

my ($fh, $path) = tempfile(UNLINK => 1);
close $fh or die $!;
{
    local $ENV{MATH_RICEMATH_EDL_LIB} = $path;
    local *FFI::CheckLib::find_lib = sub { die 'system search must follow explicit path' };
    is(Math::RiceMath::Edl::_library(), $path, 'explicit path wins');
}
{
    local $ENV{MATH_RICEMATH_EDL_LIB}    = q{};
    local $INC{'Alien/RiceMath.pm'}      = __FILE__;
    local *Alien::RiceMath::dynamic_libs = sub { return $path };
    local *FFI::CheckLib::find_lib       = sub { die 'system search must follow Alien' };
    is(Math::RiceMath::Edl::_library(), $path, 'optional Alien supplies the library');
}
{
    local $ENV{MATH_RICEMATH_EDL_LIB}    = 'no-such-library';
    local $INC{'Alien/RiceMath.pm'}      = __FILE__;
    local *Alien::RiceMath::dynamic_libs = sub { return };
    local *FFI::CheckLib::find_lib       = sub {
        my %args = @_;
        is($args{lib}, 'ricemath_edl_capi', 'system library stem');
        return $path;
    };
    is(Math::RiceMath::Edl::_library(), $path, 'system library precedes repository fallback');
}
{
    local $ENV{MATH_RICEMATH_EDL_LIB}    = q{};
    local $INC{'Alien/RiceMath.pm'}      = __FILE__;
    local *Alien::RiceMath::dynamic_libs = sub { die 'Alien unavailable' };
    local *FFI::CheckLib::find_lib       = sub { return };
    local *File::Spec::catfile           = sub { return 'no-such-library' };
    my $ok = eval { Math::RiceMath::Edl::_ffi(); 1 };
    ok(!$ok, 'missing library raises one error');
    like($@, qr/install the ricemath-edl C library or optional Alien::RiceMath/, 'packages to install');
    like($@, qr/set MATH_RICEMATH_EDL_LIB/,                                      'variable to set');
}
done_testing;
