use strict;
use warnings;
use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Math::RiceMath::Edl',
    VERSION_FROM     => 'lib/Math/RiceMath/Edl.pm',
    ABSTRACT         => 'Entry, descent and landing formulas over the ricemath-edl C library',
    LICENSE          => 'open_source',
    MIN_PERL_VERSION => '5.020',
    PREREQ_PM        => {'FFI::Platypus' => '2.00'},
    TEST_REQUIRES    => {'Test::More'    => 0},
    test             => {TESTS           => 't/*.t'},
);
