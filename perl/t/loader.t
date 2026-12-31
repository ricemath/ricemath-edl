use strict;
use warnings;
use Test::More;
use File::Temp          qw(tempfile);
use IPC::Open3          qw(open3);
use Symbol              qw(gensym);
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
    my @profiles;
    local *File::Spec::catfile = sub {
        my ($class, $root, $target, $profile, $name) = @_;
        push @profiles, $profile;
        my $want =
            $^O eq 'darwin'  ? 'libricemath_edl_capi.dylib'
          : $^O eq 'MSWin32' ? 'ricemath_edl_capi.dll'
          :                    'libricemath_edl_capi.so';
        is($name, $want, 'platform library filename');
        return $profile eq 'debug' ? $path : 'no-such-library';
    };
    is(Math::RiceMath::Edl::_library(), $path, 'repository fallback after unavailable Alien and system');
    is_deeply(\@profiles, [qw(release debug)], 'repository profiles checked in order');
}
{
    local $ENV{MATH_RICEMATH_EDL_LIB} = 'no-such-library';
    my $code = q{
        BEGIN {
            require FFI::CheckLib;
            require File::Spec;
            $INC{'Alien/RiceMath.pm'} = __FILE__;
            *Alien::RiceMath::dynamic_libs = sub { return };
            *FFI::CheckLib::find_lib = sub { return };
            *File::Spec::catfile = sub { return 'no-such-library' };
        }
        use Math::RiceMath::Edl ();
    };
    my $error = gensym();
    my $pid   = open3(undef, my $out, $error, $^X, '-Ilib', '-e', $code);
    my $text  = do { local $/ = undef; <$error> };
    close $out   or die $!;
    close $error or die $!;
    waitpid $pid, 0;
    isnt($?, 0, 'loading the module without a library fails');
    like($text, qr/install the ricemath-edl C library or optional Alien::RiceMath/, 'packages to install');
    like($text, qr/set MATH_RICEMATH_EDL_LIB/,                                      'variable to set');
    my @errors = $text =~ /C library not found|install the ricemath-edl C library/g;
    is(scalar @errors, 1, 'one actionable missing-library error');
}
done_testing;
