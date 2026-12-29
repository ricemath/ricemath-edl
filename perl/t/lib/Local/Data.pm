package Local::Data;
use strict;
use warnings;
use FindBin qw($Bin);
use File::Spec;
use Exporter qw(import);

our @EXPORT_OK = qw(root reference_rows config_cases header_text);

sub root { return File::Spec->catdir($Bin, File::Spec->updir, File::Spec->updir) }

sub _lines {
    my ($path) = @_;
    open my $fh, '<', $path or die "cannot read $path: $!";
    my @lines = <$fh>;
    close $fh or die "cannot close $path: $!";
    chomp @lines;
    return @lines;
}

# The reference rows of tests/data/*.tsv: [name, [inputs], value, [gradient]]. Read in place.
sub reference_rows {
    my @rows;
    for my $file (sort glob File::Spec->catfile(root(), 'tests', 'data', '*.tsv')) {
        for my $line (_lines($file)) {
            my @c = split /\t/, $line;
            next if $line =~ /^#/ || @c < 3 || $c[0] =~ /^(?:setting_|check_)/ || $c[0] eq 'drift_cov';
            push @rows, [$c[0], [split /,/, $c[1]], $c[2] + 0, [map { $_ + 0 } split /,/, $c[3] // q{}]];
        }
    }
    return @rows;
}

sub _unescape { my ($s) = @_; $s =~ s/\\n/\n/g; $s =~ s/\\r/\r/g; $s =~ s/\\t/\t/g; return $s }

# The cases of spec/config_cases.tsv: [id, form, text, expect, checks].
sub config_cases {
    my @cases;
    for my $line (_lines(File::Spec->catfile(root(), 'spec', 'config_cases.tsv'))) {
        next if $line eq q{} || $line =~ /^#/;
        my @c = split /\t/, $line, -1;
        push @cases, [$c[0], $c[1], _unescape($c[2]), $c[3], $c[4] // q{}];
    }
    return @cases;
}

sub header_text {
    my $text = do {
        local $/ = undef;
        open my $fh, '<', File::Spec->catfile(root(), 'capi', 'include', 'ricemath_edl.h') or die $!;
        <$fh>;
    };
    return $text;
}

1;
