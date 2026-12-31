package Math::RiceMath::Edl;
use strict;
use warnings;
use Carp           qw(croak);
use Exporter       qw(import);
use File::Basename qw(dirname);
use File::Spec;
use FFI::CheckLib ();
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer          qw(scalar_to_buffer buffer_to_scalar);
use Math::RiceMath::Edl::Functions ();

our $VERSION = '0.1.0';

our @EXPORT_OK = (
    @Math::RiceMath::Edl::Functions::NAMES,
    @Math::RiceMath::Edl::Functions::EXTRA_NAMES,
    qw(default_settings set_default load_env_file),
);
our %EXPORT_TAGS = (all => \@EXPORT_OK);

# The functions of the generated file are also functions of this package.
for my $name (@Math::RiceMath::Edl::Functions::NAMES, @Math::RiceMath::Edl::Functions::EXTRA_NAMES) {
    no strict 'refs';    ## no critic (ProhibitNoStrict)
    *{$name} = \&{"Math::RiceMath::Edl::Functions::$name"};
}

my $LIB_NAME =
    $^O eq 'darwin'  ? 'libricemath_edl_capi.dylib'
  : $^O eq 'MSWin32' ? 'ricemath_edl_capi.dll'
  :                    'libricemath_edl_capi.so';
my ($FFI, %FN);

sub _library {
    return $ENV{MATH_RICEMATH_EDL_LIB}
      if $ENV{MATH_RICEMATH_EDL_LIB} && -f $ENV{MATH_RICEMATH_EDL_LIB};
    my $alien = eval {
        require Alien::RiceMath;
        my @paths = Alien::RiceMath->dynamic_libs;
        my ($path) = grep { -f } @paths;
        $path;
    };
    return $alien if defined $alien;
    my $system = FFI::CheckLib::find_lib(lib => 'ricemath_edl_capi');
    return $system if defined $system;
    my $here   = dirname(File::Spec->rel2abs(__FILE__));
    my $root   = File::Spec->catdir($here, (File::Spec->updir) x 4);
    my ($path) = grep { -f } map { File::Spec->catfile($root, 'target', $_, $LIB_NAME) } qw(release debug);
    return $path;
}

sub _ffi {
    return $FFI if $FFI;
    my $path = _library();
    croak 'Math::RiceMath::Edl: install the ricemath-edl C library or optional Alien::RiceMath; '
      . 'set MATH_RICEMATH_EDL_LIB to the shared library file'
      if !defined $path;
    $FFI = FFI::Platypus->new(api => 2, lib => $path);
    return $FFI;
}

# One C function by name and argument kinds. K is a text: a pointer and a length.
my %TYPE = (
    D => ['double'],
    K => ['opaque', 'size_t'],
    I => ['sint64'],
    Z => ['size_t'],
);

sub _fn {
    my ($name, @kinds) = @_;
    return $FN{$name} //= _ffi()->function($name => [map { @{$TYPE{$_} // ['opaque']} } @kinds] => 'sint32');
}

sub _sized {
    my ($name) = @_;
    return $FN{$name} //= _ffi()->function($name => [] => 'size_t');
}

# ---- errors ---------------------------------------------------------------------------
package Math::RiceMath::Edl::Error;
use overload '""' => \&message, 'bool' => sub { 1 }, fallback => 1;

my %STATUS = (
    1  => 'NullPointer',
    2  => 'Internal',
    3  => 'BadArgument',
    4  => 'LengthMismatch',
    10 => 'OutOfRange',
    11 => 'NotFinite',
    12 => 'BadSetting',
    20 => 'BadStdDev',
    21 => 'BadCorrelation',
    22 => 'Unavailable',
    30 => 'UnknownKey',
    31 => 'UnknownSet',
    32 => 'BadNumber',
    33 => 'OutOfRange',
    34 => 'NegativeStdDev',
    35 => 'BadSyntax',
    36 => 'TooDeep',
    37 => 'DuplicateKey',
    38 => 'DuplicateSection',
    39 => 'NotSupported',
);

sub new {
    my ($class, %f) = @_;
    return bless {line => 0, argument => q{}, reason => q{}, file => undef, %f}, $class;
}
sub kind      { return $_[0]{kind} }
sub argument  { return $_[0]{argument} }
sub reason    { return $_[0]{reason} }
sub line      { return $_[0]{line} }
sub file      { return $_[0]{file} }
sub status    { return $_[0]{status} }
sub bad_index { return $_[0]{bad_index} }

sub message {
    my ($self) = @_;
    my $where = q{};
    if (defined $self->{file}) {
        $where = $self->{line} ? "$self->{file}:$self->{line}: " : "$self->{file}: ";
    } elsif ($self->{line}) {
        $where = "line $self->{line}: ";
    }
    my $arg = length $self->{argument} ? " (argument $self->{argument})" : q{};
    return "$where$self->{kind}: $self->{reason}$arg";
}

sub throw {
    my ($class, %f) = @_;
    die $class->new(%f);    ## no critic (RequireCarping)
}

sub from_status {
    my ($class, $status, $detail, %extra) = @_;
    return $class->new(
        status   => $status,
        kind     => $STATUS{$status} // "Status$status",
        argument => $detail->{argument} || $extra{argument} || q{},
        reason   => $detail->{reason},
        line     => $detail->{line},
        %extra{grep { $_ ne 'argument' } keys %extra},
    );
}

# ---- an uncertain number ----------------------------------------------------------------
package Math::RiceMath::Edl::Uncertain;
use overload
  '""'     => sub { return "$_[0]{value} +- $_[0]{std_dev}" },
  '0+'     => sub { $_[0]{value} },
  fallback => 1;

sub new {
    my ($class, $value, $std_dev, $warning) = @_;
    return bless {value => $value, std_dev => $std_dev // 0, warning => $warning}, $class;
}
sub value   { return $_[0]{value} }
sub std_dev { return $_[0]{std_dev} }
sub warning { return $_[0]{warning} }

# ---- the C boundary: structs are packed strings -----------------------------------------
package Math::RiceMath::Edl;

my $DETAIL_SIZE = 56;
my %WARNING     = (1 => 'NearLimit', 2 => 'OutsideCalibration');

sub _text {
    my ($ptr, $len) = @_;
    return q{} if !$ptr || !$len;
    return buffer_to_scalar($ptr, $len);
}

sub _unpack_detail {
    my ($buf) = @_;
    my ($kind, $arg, $arg_len, $why, $why_len, $line, $start, $end) = unpack 'l x4 Q Q Q Q L L L', $buf;
    return {
        kind     => $kind,
        line     => $line,
        start    => $start,
        end      => $end,
        argument => _text($arg, $arg_len),
        reason   => _text($why, $why_len),
    };
}

# Call a C function. Each argument is [kind, value]: D double, I integer, Z size, P pointer
# number, B a buffer (a reference to a string), K a text (a reference to a string; pointer and
# length). The detail record is added at the end.
sub _invoke {
    my ($name, @args) = @_;
    my $detail = "\0" x $DETAIL_SIZE;
    my (@kinds, @c);
    for my $arg (@args, ['T', \$detail]) {
        my ($k, $v) = @{$arg};
        push @kinds, $k;
        if    ($k eq 'K')              { my ($p, $n) = scalar_to_buffer ${$v}; push @c, $p, $n }
        elsif ($k eq 'B' or $k eq 'T') { push @c, (scalar_to_buffer ${$v})[0] }
        else                           { push @c, $v }
    }
    my $status = _fn($name, @kinds)->(@c);
    return ($status, _unpack_detail($detail));
}

sub _die_status {
    my ($status, $detail, %extra) = @_;
    if (   $extra{text}
        && $detail->{line}
        && $detail->{end} > $detail->{start}
        && $detail->{end} <= length $extra{text})
    {
        $extra{argument} = substr $extra{text}, $detail->{start}, $detail->{end} - $detail->{start};
    }
    delete $extra{text};
    die Math::RiceMath::Edl::Error->from_status($status, $detail, %extra);    ## no critic (RequireCarping)
}

# ---- settings ---------------------------------------------------------------------------
package Math::RiceMath::Edl::Settings;
use Carp                  qw(croak);
use FFI::Platypus::Buffer qw(scalar_to_buffer);

my ($SIZE, $ALIGN, $INFO);

sub new {
    my ($class) = @_;
    $SIZE  //= Math::RiceMath::Edl::_sized('rm_edl_settings_size')->();
    $ALIGN //= Math::RiceMath::Edl::_sized('rm_edl_settings_align')->();
    my $raw  = "\0" x ($SIZE + $ALIGN);
    my $addr = (scalar_to_buffer $raw)[0];
    my $self = bless {raw => $raw, offset => (-$addr) % $ALIGN, origin => {}}, $class;
    my ($st, $d) = Math::RiceMath::Edl::_invoke('rm_edl_settings_default', [P => $self->ptr]);
    Math::RiceMath::Edl::_die_status($st, $d) if $st;
    return $self;
}

# The address of the block of the C library: a part of `raw`, at an aligned address.
sub ptr { my ($self) = @_; return (scalar_to_buffer $self->{raw})[0] + $self->{offset} }

sub _run {
    my ($self, $name, @args) = @_;
    return Math::RiceMath::Edl::_invoke($name, [P => $self->ptr], @args);
}

sub copy {
    my ($self) = @_;
    my $other = ref($self)->new;
    substr($other->{raw}, $other->{offset}, $SIZE) = substr $self->{raw}, $self->{offset}, $SIZE;
    $other->{origin} = {%{$self->{origin}}};
    return $other;
}

sub from_file { my ($class, $path) = @_; return $class->new->apply_file($path) }
sub from_env  { my ($class, $env)  = @_; return $class->new->apply_env($env) }

sub _apply_text {
    my ($self, $name, $text, $file) = @_;
    my $before = $self->_snapshot;
    my $count  = "\0" x 8;
    my ($st, $d) = $self->_run($name, [K => \$text], [B => \$count]);
    Math::RiceMath::Edl::_die_status($st, $d, text => $text, file => $file) if $st;
    return (unpack('Q', $count), $before);
}

sub apply_yaml {
    my ($self, $text, $file) = @_;
    my ($count, $before) = $self->_apply_text('rm_edl_settings_apply_yaml', $text, $file);
    $self->_note($before, 'file ' . ($file // 'yaml text'));
    return $count;
}

sub apply_env_text {
    my ($self, $text, $file) = @_;
    my ($count, $before) = $self->_apply_text('rm_edl_settings_apply_env_text', $text, $file);
    $self->_note($before, $file // 'env text');
    return $count;
}

sub _slurp {
    my ($path) = @_;
    open my $fh, '<:raw', $path or croak "cannot read $path: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or croak "cannot close $path: $!";
    return $text;
}

sub apply_file {
    my ($self, $path) = @_;
    $self->apply_yaml(_slurp($path), $path);
    return $self;
}

sub apply_env {
    my ($self, $env) = @_;
    $env //= \%ENV;
    my $before = $self->_snapshot;
    for my $name (sort keys %{$env}) {
        my ($value, $applied) = ($env->{$name}, "\0" x 4);
        my ($st,    $d) = $self->_run('rm_edl_settings_apply_env_var', [K => \$name], [K => \$value], [B => \$applied]);
        Math::RiceMath::Edl::_die_status($st, $d, argument => $name) if $st;
    }
    $self->_note($before, 'environment variable');
    return $self;
}

sub get {
    my ($self, $key) = @_;
    my $out = "\0" x 16;
    my ($st, $d) = $self->_run('rm_edl_settings_get', [K => \$key], [B => \$out]);
    Math::RiceMath::Edl::_die_status($st, $d, argument => $key) if $st;
    my ($value, $sd) = unpack 'd d', $out;
    return wantarray ? ($value, $sd) : $value;
}

sub std_dev { my ($self, $key) = @_; return ($self->get($key))[1] }

sub set {
    my ($self, $key, $value, $std_dev) = @_;
    my ($st, $d) = $self->_run('rm_edl_settings_set', [K => \$key], [D => $value], [D => $std_dev // 0]);
    Math::RiceMath::Edl::_die_status($st, $d, argument => $key) if $st;
    $self->{origin}{$key =~ s/_sd\z//r} = 'program';
    return $self;
}

sub set_fraction {
    my ($self, $key, $num, $den) = @_;
    my ($st, $d) = $self->_run('rm_edl_settings_set_fraction', [K => \$key], [I => $num], [I => $den]);
    Math::RiceMath::Edl::_die_status($st, $d, argument => $key) if $st;
    $self->{origin}{$key} = 'program';
    return $self;
}

sub set_named {
    my ($self, $key, $name) = @_;
    my ($st, $d) = $self->_run('rm_edl_settings_set_named', [K => \$key], [K => \$name]);
    Math::RiceMath::Edl::_die_status($st, $d, argument => $key) if $st;
    $self->{origin}{$key} = 'program';
    return $self;
}

sub validate {
    my ($self) = @_;
    my ($st, $d) = $self->_run('rm_edl_settings_validate');
    Math::RiceMath::Edl::_die_status($st, $d) if $st;
    return 1;
}

sub yaml {
    my ($self) = @_;
    my $needed = "\0" x 8;
    my ($st, $d) = $self->_run('rm_edl_settings_yaml', [P => 0], [Z => 0], [B => \$needed]);
    Math::RiceMath::Edl::_die_status($st, $d) if $st;
    my $size = unpack 'Q', $needed;
    my $buf  = "\0" x ($size + 1);
    ($st, $d) = $self->_run('rm_edl_settings_yaml', [B => \$buf], [Z => $size], [B => \$needed]);
    Math::RiceMath::Edl::_die_status($st, $d) if $st;
    return substr $buf, 0, $size;
}

sub fingerprint {
    my ($self) = @_;
    my $out = "\0" x 8;
    my ($st, $d) = $self->_run('rm_edl_settings_fingerprint', [B => \$out]);
    Math::RiceMath::Edl::_die_status($st, $d) if $st;
    return unpack 'Q', $out;
}

# The entries of the list of settings: key, unit, citation, locator.
sub _info {
    return @{$INFO} if $INFO;
    my @rows;
    my $count = Math::RiceMath::Edl::_sized('rm_edl_settings_info_count')->();
    for my $i (0 .. $count - 1) {
        my $out = "\0" x 88;
        my ($st, undef) = Math::RiceMath::Edl::_invoke('rm_edl_settings_info', [Z => $i], [B => \$out]);
        next if $st;
        my ($k, $kl, $u, $ul, $c, $cl, $l, $ll) = unpack 'Q8', $out;
        push @rows,
          {
            key      => Math::RiceMath::Edl::_text($k, $kl),
            unit     => Math::RiceMath::Edl::_text($u, $ul),
            citation => Math::RiceMath::Edl::_text($c, $cl),
            locator  => Math::RiceMath::Edl::_text($l, $ll),
          };
    }
    $INFO = \@rows;
    return @rows;
}

# The value of each key. A set field has no number: it shows its set and its member keys.
sub _snapshot {
    my ($self) = @_;
    my %now;
    my $yaml = $self->yaml;
    for my $row (_info()) {
        my $key = $row->{key};
        my @got = eval { $self->get($key) };
        if (@got) { $now{$key} = join q{ }, @got; next }
        $now{$key} = 'set ' . ($yaml =~ /set: (\S+)/ ? $1 : q{});
        for my $member ($self->_members($yaml)) {
            my @m = eval { $self->get("$key.$member") };
            $now{"$key.$member"} = join q{ }, @m if @m;
        }
    }
    return \%now;
}

sub _members {
    my ($self, $yaml) = @_;
    my %seen;
    for my $line (split /\n/, $yaml) {
        $seen{$1} = 1 if $line =~ /^\s+([a-z0-9_]+):/ && $1 ne 'set' && $1 !~ /_sd\z/;
    }
    my @members = sort keys %seen;
    return @members;
}

sub _note {
    my ($self, $before, $origin) = @_;
    my $after = $self->_snapshot;
    for my $key (keys %{$after}) {
        $self->{origin}{$key} = $origin if !defined $before->{$key} || $before->{$key} ne $after->{$key};
    }
    return;
}

# Each key with value, standard deviation, unit, citation and origin.
# Text, or a hash reference when the argument is true.
sub describe {
    my ($self, $as_hash) = @_;
    my (%rows, @order);
    my $snapshot = $self->_snapshot;
    for my $row (_info()) {
        my $key  = $row->{key};
        my $cite = $row->{citation};
        $cite .= "; locator: $row->{locator}" if length $row->{locator} && $row->{locator} ne q{-};
        for my $name ($key, grep { /^\Q$key\E\./ } sort keys %{$snapshot}) {
            next if !defined $snapshot->{$name};
            my ($value, $sd) = split / /, $snapshot->{$name};
            my $is_set = $snapshot->{$name} =~ /^set (.*)/;
            push @order, $name;
            $rows{$name} = {
                value    => $is_set ? undef : $value + 0,
                std_dev  => $is_set ? undef : $sd + 0,
                unit     => $row->{unit},
                citation => $cite,
                set      => $is_set ? $1 : undef,
                origin   => $self->{origin}{$name} // $self->{origin}{$key} // 'default',
            };
        }
    }
    return \%rows if $as_hash;
    return join "\n", map {
        my $r = $rows{$_};
        my $v = defined $r->{value} ? $r->{value}         : "set $r->{set}";
        my $t = $r->{std_dev}       ? " +- $r->{std_dev}" : q{};
        "$_ = $v$t  [$r->{unit}]  from $r->{origin}\n    citation: $r->{citation}"
    } @order;
}

# ---- the default settings and the calls --------------------------------------------------
package Math::RiceMath::Edl;
use Scalar::Util ();

my $DEFAULT;

# Defaults, then the file that RICEMATH_CONFIG names, then the RICEMATH_EDL_* variables.
sub default_settings {
    return $DEFAULT //= do {
        my $s = Math::RiceMath::Edl::Settings->new;
        $s->apply_file($ENV{RICEMATH_CONFIG}) if $ENV{RICEMATH_CONFIG};
        $s->apply_env(\%ENV);
        $s;
    };
}

sub set_default {
    my ($settings) = @_;
    croak 'set_default needs a Math::RiceMath::Edl::Settings object'
      if !ref $settings || !$settings->isa('Math::RiceMath::Edl::Settings');
    $DEFAULT = $settings;
    return $settings;
}

sub load_env_file {
    my ($path) = @_;
    my $s = Math::RiceMath::Edl::Settings->new;
    $s->apply_env_text(Math::RiceMath::Edl::Settings::_slurp($path), $path);
    return $s;
}

sub _std_of {
    my ($x) = @_;
    return Scalar::Util::blessed($x) && $x->can('std_dev') ? $x->std_dev : 0;
}

sub _warning {
    my ($kind, $ptr, $len) = @_;
    return if !$kind;
    return {kind => $WARNING{$kind} // $kind, input => _text($ptr, $len)};
}

# The C arguments of a header kind string. `$named` has the buffers by kind letter.
sub _c_args {
    my ($kinds, $o, $key, $named, $values) = @_;
    my @args;
    my @vals = @{$values // []};
    for my $k (split //, $kinds) {
        if    ($k eq 'S') { push @args, [P => ($o->{settings} // default_settings())->ptr] }
        elsif ($k eq 'K') { push @args, [K => \$key] }
        elsif ($k eq 'D') { push @args, [D => shift @vals] }
        elsif ($k eq 'T') { next }
        else              { push @args, [B => $named->{$k}] }
    }
    return @args;
}

sub _plain_call {
    my ($spec, $values, $o) = @_;
    my $cal = $o->{calibration};
    for my $pair (@{$spec->{plain}}) {
        my ($sym, $kinds) = @{$pair};
        next if ($kinds =~ /K/ ? 1 : 0) != (defined $cal ? 1 : 0);
        my @outs     = map { "\0" x 8 } 1 .. $spec->{nout};
        my @out_refs = map { \$_ } @outs;
        my @args =
          map { $_->[0] eq 'B' ? [B => shift @out_refs] : $_ } _c_args($kinds, $o, $cal, {O => undef}, $values);
        my ($st, $d) = _invoke($sym, @args);
        _die_status($st, $d) if $st;
        return map { unpack 'd', $_ } @outs;
    }
    return;
}

sub _uncertain_call {
    my ($spec, $values, $sds, $o) = @_;
    my $nin = $spec->{nin};
    my $key = $o->{calibration} // $spec->{default_key};
    my ($sym, $kinds) = @{defined $o->{correlation} ? $spec->{p} : $spec->{u}};
    Math::RiceMath::Edl::Error->throw(
        kind     => 'UnknownSet',
        argument => 'calibration',
        reason   => 'a calibration key is required'
    ) if $kinds =~ /K/ && !defined $key;
    my $out   = "\0" x (40 * $spec->{nout});
    my %named = (U => \$out);
    if (defined $o->{correlation}) {
        my @rows = @{$o->{correlation}};
        Math::RiceMath::Edl::Error->throw(
            kind     => 'BadCorrelation',
            argument => 'correlation',
            reason   => "the matrix must be $nin by $nin"
        ) if @rows != $nin || grep { @{$_} != $nin } @rows;
        my ($v, $e, $r) = (pack('d*', @{$values}), pack('d*', @{$sds}), pack 'd*', map { @{$_} } @rows);
        my $grad = "\0" x (8 * $nin * $spec->{nout});
        %named = (V => \$v, E => \$e, R => \$r, U => \$out, G => \$grad);
    } else {
        my $i = pack 'd*', map { ($values->[$_], $sds->[$_]) } 0 .. $nin - 1;
        %named = (I => \$i, U => \$out);
    }
    my ($st, $d) = _invoke($sym, _c_args($kinds, $o, $key, \%named));
    _die_status($st, $d) if $st;
    return map {
        my ($v, $s, $wk, $wp, $wl) = unpack 'd d l x4 Q Q', substr $out, 40 * $_, 40;
        Math::RiceMath::Edl::Uncertain->new($v, $s, _warning($wk, $wp, $wl));
    } 0 .. $spec->{nout} - 1;
}

# One call of a generated function: numbers, then an optional hash of options:
# settings, calibration, std_dev (a list with one standard deviation for each input), correlation.
sub _call {
    my ($spec, @args) = @_;
    my $o     = ref $args[-1] eq 'HASH' ? pop @args : {};
    my %known = map { $_ => 1 } qw(settings calibration std_dev correlation);
    my ($bad) = grep { !$known{$_} } sort keys %{$o};
    croak "unknown option $bad"                                                  if defined $bad;
    croak "the function takes $spec->{nin} numbers, " . scalar(@args) . ' given' if @args != $spec->{nin};
    my @sds = map { _std_of($_) } @args;
    if (defined $o->{std_dev}) {
        my @given = @{$o->{std_dev}};
        croak "std_dev needs $spec->{nin} entries" if @given != $spec->{nin};
        @sds = map { $given[$_] // $sds[$_] } 0 .. $#sds;
    }
    my @values    = map                                                        { 0 + $_ } @args;
    my $uncertain = defined $o->{correlation} || defined $o->{std_dev} || grep { Scalar::Util::blessed($_) } @args;
    if (!$uncertain) {
        my @plain = _plain_call($spec, \@values, $o);
        return wantarray ? @plain : $plain[0] if @plain;
    }
    my @res = _uncertain_call($spec, \@values, \@sds, $o);
    my @out = $uncertain ? @res : map { $_->value } @res;
    return wantarray ? @out : $out[0];
}

# Array and record calls share the scalar binding's status and settings boundary.
sub _extra_options {
    my ($args, @known) = @_;
    my $o     = ref $args->[-1] eq 'HASH' ? pop @{$args} : {};
    my %known = map { $_ => 1 } @known;
    my ($bad) = grep { !$known{$_} } sort keys %{$o};
    croak "unknown option $bad" if defined $bad;
    return $o;
}

sub _arrays {
    my ($count, @arrays) = @_;
    croak "the function takes $count arrays"      if @arrays != $count;
    croak 'each input must be an array reference' if grep { ref $_ ne 'ARRAY' } @arrays;
    my $n = @{$arrays[0]};
    Math::RiceMath::Edl::Error->throw(
        kind     => 'LengthMismatch',
        argument => 'inputs',
        reason   => 'input arrays must have equal lengths'
    ) if grep { @{$_} != $n } @arrays;
    return ($n, map { my $buf = pack 'd*', @{$_}; \$buf } @arrays);
}

sub _record {
    my ($sym, $format, $names, @args) = @_;
    my $out = "\0" x length pack $format, (0) x @{$names};
    my ($st, $d) = _invoke($sym, @args, [B => \$out]);
    _die_status($st, $d) if $st;
    my @values = unpack $format, $out;
    my %record;
    @record{@{$names}} = @values;
    return \%record;
}

sub _batch {
    my ($spec, @args) = @_;
    my ($sym, $count, $mode) = @{$spec};
    my $o = _extra_options(\@args, $mode eq 'K' ? 'calibration' : $mode eq 'S' ? 'settings' : ());
    my ($n, @buffers) = _arrays($count, @args);
    my @c;
    if ($mode eq 'K') {
        Math::RiceMath::Edl::Error->throw(
            kind     => 'UnknownSet',
            argument => 'calibration',
            reason   => 'a calibration key is required'
        ) if !defined $o->{calibration};
        push @c, [K => \$o->{calibration}];
    } elsif ($mode eq 'S') {
        push @c, [P => ($o->{settings} // default_settings())->ptr];
    }
    my $out = "\0" x (8 * $n);
    my $bad = "\0" x 8;
    my ($st, $d) = _invoke($sym, @c, (map { [B => $_] } @buffers), [Z => $n], [B => \$out], [Z => $n], [B => \$bad]);
    _die_status($st, $d, bad_index => unpack('Q', $bad)) if $st;
    return [unpack 'd*', $out];
}

sub _mixture_coefficient {
    my ($sym, $keys, $fractions) = @_;
    croak 'mixture_coefficient takes keys and mass fraction arrays' if @_ != 3 || ref $keys ne 'ARRAY';
    my ($n, $mass) = _arrays(1, $fractions);
    croak 'keys and mass fractions must have equal lengths' if @{$keys} != $n;
    my @texts = map { "$_" } @{$keys};
    my $ptrs  = pack 'Q*', map { (scalar_to_buffer $_)[0] } @texts;
    my $lens  = pack 'Q*', map { length $_ } @texts;
    my $out   = "\0" x 16;
    my ($st, $d) = _invoke($sym, [B => \$ptrs], [B => \$lens], [B => $mass], [Z => $n], [B => \$out]);
    _die_status($st, $d) if $st;
    return Math::RiceMath::Edl::Uncertain->new(unpack 'd d', $out);
}

sub _within_deployment_limits {
    my ($sym, $mach, $pressure, $limits) = @_;
    my @names = qw(mach_min mach_max dynamic_pressure_min_pa dynamic_pressure_max_pa);
    croak 'within_deployment_limits takes mach, pressure and a limits hash' if @_ != 4 || ref $limits ne 'HASH';
    croak 'limits must contain exactly the four range fields'
      if keys %{$limits} != @names || grep { !defined $limits->{$_} } @names;
    my $buf = pack 'd*', @{$limits}{@names};
    return _record(
        $sym, 'l5',
        [qw(mach_min mach_max dynamic_pressure_min dynamic_pressure_max all)],
        [D => $mach],
        [D => $pressure],
        [B => \$buf]
    );
}

sub _wind_drift {
    my ($sym, @args)    = @_;
    my ($n,   @buffers) = _arrays(4, @args);
    return _record($sym, 'd3', [qw(east_m north_m time_s)], (map { [B => $_] } @buffers), [Z => $n]);
}

sub _landing_ellipse {
    my ($sym, $covariance, $k) = @_;
    croak 'landing_ellipse takes a two by two covariance matrix and k'
      if @_ != 3
      || ref $covariance ne 'ARRAY'
      || @{$covariance} != 2
      || grep { ref $_ ne 'ARRAY' || @{$_} != 2 } @{$covariance};
    my $buf = pack 'd*', map { @{$_} } @{$covariance};
    return _record($sym, 'd4', [qw(major_m minor_m angle_rad share_inside)], [B => \$buf], [D => $k]);
}

sub _is_blacked_out {
    my ($sym, @args) = @_;
    my $o = _extra_options(\@args, 'settings');
    croak 'is_blacked_out takes two numbers' if @args != 2;
    my @c;
    if (defined $o->{settings}) {
        $sym = $Math::RiceMath::Edl::Functions::BLACKOUT_WITH;
        push @c, [P => $o->{settings}->ptr];
    }
    my $out = "\0" x 4;
    my ($st, $d) = _invoke($sym, @c, (map { [D => $_] } @args), [B => \$out]);
    _die_status($st, $d) if $st;
    return unpack 'l', $out;
}

# Report a missing C library when the Perl module is loaded.
_ffi();

1;

__END__

=head1 NAME

Math::RiceMath::Edl - entry, descent and landing formulas of the ricemath library

=head1 SYNOPSIS

    use Math::RiceMath::Edl qw(plasma_frequency);
    my $hz = plasma_frequency(1e16);

See F<README.md> in the distribution for the user page.

=cut
