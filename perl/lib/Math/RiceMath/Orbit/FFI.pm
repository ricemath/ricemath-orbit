package Math::RiceMath::Orbit::FFI;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);

# Load at runtime so perl -c works without the optional FFI dependency.
require FFI::Platypus;
FFI::Platypus->VERSION(2.00);
require FFI::Platypus::Record;
require FFI::Platypus::Buffer;
FFI::Platypus::Buffer->import(qw(scalar_to_buffer));
use Math::RiceMath::Orbit::Error;
use Math::RiceMath::Orbit::Measured;
## no critic (Modules::ProhibitMultiplePackages) -- C record classes belong to this internal loader.
package Math::RiceMath::Orbit::FFI::Detail {
    FFI::Platypus::Record::record_layout_1(
        'sint32'      => 'code',
        'uint32'      => 'set',
        'uint64'      => 'expected',
        'uint64'      => 'found',
        'uint64'      => 'index',
        'double'      => 'expected_value',
        'double'      => 'found_value',
        'string(32)'  => 'field',
        'string(128)' => 'reason'
    );
}
## no critic (Modules::ProhibitMultiplePackages) -- C record classes belong to this internal loader.
package Math::RiceMath::Orbit::FFI::Hohmann {
    FFI::Platypus::Record::record_layout_1( map { ( 'double' => $_ ) } qw(dv1 dv2 tof) );
}
## no critic (Modules::ProhibitMultiplePackages) -- C record classes belong to this internal loader.
package Math::RiceMath::Orbit::FFI::HohmannF32 {
    FFI::Platypus::Record::record_layout_1( map { ( 'float' => $_ ) } qw(dv1 dv2 tof) );
}
## no critic (Modules::ProhibitMultiplePackages) -- C record classes belong to this internal loader.
package Math::RiceMath::Orbit::FFI::Bielliptic {
    FFI::Platypus::Record::record_layout_1( map { ( 'double' => $_ ) } qw(dv1 dv2 dv3 tof) );
}
## no critic (Modules::ProhibitMultiplePackages) -- C record classes belong to this internal loader.
package Math::RiceMath::Orbit::FFI::BiellipticF32 {
    FFI::Platypus::Record::record_layout_1( map { ( 'float' => $_ ) } qw(dv1 dv2 dv3 tof) );
}
## no critic (Modules::ProhibitMultiplePackages) -- C record classes belong to this internal loader.
package Math::RiceMath::Orbit::FFI::Rates {
    FFI::Platypus::Record::record_layout_1( map { ( 'double' => $_ ) }
            qw(raan_dot argp_dot mean_anomaly_dot) );
}
## no critic (Modules::ProhibitMultiplePackages) -- C record classes belong to this internal loader.
package Math::RiceMath::Orbit::FFI::RatesF32 {
    FFI::Platypus::Record::record_layout_1( map { ( 'float' => $_ ) }
            qw(raan_dot argp_dot mean_anomaly_dot) );
}

## no critic (Modules::ProhibitMultiplePackages) -- C record classes belong to this internal loader.
package Math::RiceMath::Orbit::FFI::Tle {
    FFI::Platypus::Record::record_layout_1(
        'uint32'   => 'satnum',
        'uint8'    => 'classification',
        'uint8[8]' => 'designator',
        'uint32'   => 'epoch_year',
        'double'   => 'epoch_day',
        'double'   => 'ndot',
        'double'   => 'nddot',
        'double'   => 'bstar',
        'uint8'    => 'ephemeris_type',
        'uint32'   => 'element_number',
        'double'   => 'inclination',
        'double'   => 'raan',
        'double'   => 'eccentricity',
        'double'   => 'arg_perigee',
        'double'   => 'mean_anomaly',
        'double'   => 'mean_motion',
        'uint32'   => 'rev_number'
    );
}
## no critic (Modules::ProhibitMultiplePackages) -- C record classes belong to this internal loader.
package Math::RiceMath::Orbit::FFI::Sgp4 {
    FFI::Platypus::Record::record_layout_1( 'uint64[64]' => 'words' );
}

# Structs contain only contiguous scalars; keep packed buffers alive until the C call returns.
my %shapes = (
    Vector      => [qw(v:3)],
    State       => [qw(r:3 v:3)],
    Lambert     => [qw(v1:3 v2:3)],
    Classical   => [qw(p e i raan argp nu)],
    Equinoctial => [qw(p f g h k l)],
    Delaunay    => [qw(big_l big_g big_h l g h)],
    Pair        => [qw(axis time)],
    Lagrange    => [qw(l1:3 l2:3 l3:3 l4:3 l5:3)],
    Matrix6     => [qw(m:36)],
    Covariance  => [qw(m:36)],
);
my $ffi;

sub width {
    my ($shape) = @_;
    my $n = 0;
    for my $field ( @{ $shapes{$shape} } ) {
        my ( undef, $size ) = split /:/xms, $field;
        $n += $size // 1;
    }
    return $n;
}

sub sized_input {
    my ( $value, $size ) = @_;
    return if !defined $value;
    croak Math::RiceMath::Orbit::Error::InvalidInput->new(
        message => $size == 3 ? 'Vector requires three values' : "Expected $size values" )
        if ref $value ne 'ARRAY' || @{$value} != $size;
    return [ @{$value} ];
}

sub array_input {
    my ( $value, $shape ) = @_;
    return if !defined $value;
    if ( $shape eq 'Vector' ) {
        croak Math::RiceMath::Orbit::Error::InvalidInput->new(
            message => 'Vector requires three values' )
            if ref $value ne 'ARRAY' || @{$value} != 3;
        return [ @{$value} ];
    }
    croak Math::RiceMath::Orbit::Error::InvalidInput->new(
        message => 'Expected element or state hash' )
        if ref $value ne 'HASH';
    my @values;
    for ( @{ $shapes{$shape} } ) {
        my ( $field, $size ) = split /:/xms, $_;
        push @values, $size ? @{ sized_input( $value->{$field}, $size ) // [] } : $value->{$field};
    }
    croak Math::RiceMath::Orbit::Error::InvalidInput->new( message => 'Incomplete input record' )
        if @values != width($shape) || grep { !defined } @values;
    return \@values;
}

sub array_result {
    my ( $values, $shape ) = @_;
    return $values                                        if $shape eq 'Vector';
    return [ map { [ splice @{$values}, 0, 6 ] } 1 .. 6 ] if $shape eq 'Matrix6';
    my %result;
    for ( @{ $shapes{$shape} } ) {
        my ( $field, $size ) = split /:/xms, $_;
        $result{$field} = $size ? [ splice @{$values}, 0, $size ] : shift @{$values};
    }
    return \%result;
}

sub marshal {
    my ( $values, $input_shapes, $single ) = @_;
    my @buffers;
    for my $index ( 0 .. $#{$input_shapes} ) {
        next if !$input_shapes->[$index] || !defined $values->[$index];
        my $parts = array_input( $values->[$index], $input_shapes->[$index] );
        $buffers[$index] = pack $single ? 'f*' : 'd*', @{$parts};
        ( $values->[$index] ) = scalar_to_buffer( $buffers[$index] );
    }
    return map { \$_ } @buffers;
}

sub instance {
    return $ffi if $ffi;
    my $path = Math::RiceMath::Orbit::find_library();
    $ffi = FFI::Platypus->new( api => 2, lib => $path );
    return $ffi;
}

# Measured call: flat inputs go to the C propagate export; see Math::RiceMath::Orbit::Measured.
sub measured_output_plan {
    my ( $layout, $fields ) = @_;
    return ( ['value'], sub { return $_[0]->[0] } ) if !$layout;
    if ( exists $shapes{$layout} ) {
        my @labels;
        for ( @{ $shapes{$layout} } ) {
            my ( $field, $size ) = split /:/xms, $_;
            push @labels, $size ? ( map {"$field\[$_]"} 0 .. $size - 1 ) : $field;
        }
        return ( \@labels, sub { return array_result( [ @{ $_[0] } ], $layout ) } );
    }
    return (
        $fields,
        sub {
            my ($list) = @_;
            my %hash;
            @hash{ @{$fields} } = @{$list};
            return \%hash;
        }
    );
}

## no critic (Subroutines::ProhibitManyArgs) -- Internal helper matches the function table metadata.
sub measured_call {
    my ( $meta, @arguments ) = @_;
    my ( $name, $names, $input_shapes, $single, $layout, $fields ) = @{$meta};
    croak Math::RiceMath::Orbit::Error::InvalidInput->new(
        message => "$name does not take measured inputs" )
        if !Math::RiceMath::Orbit::Measured::supported($name);
    my @field_lists = map { $_ ? $shapes{$_} : undef } @{$input_shapes};
    my ( $values, $devs, $labels, $revs )
        = Math::RiceMath::Orbit::Measured::flatten( \@arguments, $names, $input_shapes,
        \@field_lists );
    my ( $outputs, $group ) = measured_output_plan( $layout, $fields );
    my ( $n,       $m )     = ( scalar @{$values}, scalar @{$outputs} );
    my $pack = $single ? 'f*'    : 'd*';
    my $size = $single ? 4       : 8;
    my $type = $single ? 'float' : 'double';
    my @in   = ( pack( $pack, @{$values} ), pack( $pack, @{$devs} ) );
    my @out  = (
        "\0" x ( $size * $m ),
        "\0" x ( $size * $m ),
        "\0" x ( 4 * $m ),
        "\0" x ( $size * $m * $n )
    );
    my @ptrs  = map { ( scalar_to_buffer($_) )[0] } @in, @out;
    my $cname = 'rm_orbit_' . $name . '_propagate' . ( $single ? '_f32' : q{} );
    my @types = (
        'opaque', 'opaque', 'opaque',
        defined $revs ? 'uint32' : (),
        ('opaque') x 4,
        'record(Math::RiceMath::Orbit::FFI::Detail)*'
    );
    my $call   = instance()->function( $cname => \@types => 'sint32' );
    my $detail = Math::RiceMath::Orbit::FFI::Detail->new;
    my $status
        = $call->call( @ptrs[ 0, 1 ], undef, defined $revs ? $revs : (), @ptrs[ 2 .. 5 ], $detail );
    Math::RiceMath::Orbit::Error->throw($detail) if $status;
    my %raw = (
        value    => [ unpack $pack, $out[0] ],
        std_dev  => [ unpack $pack, $out[1] ],
        note     => [ unpack 'l*',  $out[2] ],
        gradient => [ unpack $pack, $out[3] ],
    );
    return Math::RiceMath::Orbit::Measured::result( $name, \%raw, $labels, $outputs, $group );
}

## no critic (Subroutines::ProhibitManyArgs) -- Internal factory matches the function table metadata.
sub wrapper {
    my ( $class, $cname, $args, $single, $layout, $fields ) = @_;
    my $type = $single ? 'float' : 'double';
    my ( @input_shapes, @types );
    for ( @{$args} ) {
        my ( $name, $shape ) = split /:/xms, $_;
        push @input_shapes, $shape;
        push @types,
              $shape                                          ? 'opaque'
            : $name eq 'revs' || $name eq 'days'              ? 'uint32'
            : $name eq 'direction' || $name eq 'right_branch' ? 'sint32'
            :                                                   $type;
    }
    my $array  = $layout && exists $shapes{$layout};
    my $result = $layout ? __PACKAGE__ . '::' . $layout . ( $single ? 'F32' : q{} ) : undef;
    my $out_type
        = $array  ? $type . '[' . width($layout) . ']'
        : $layout ? "record($result)*"
        :           "$type*";
    ( my $plain_name = $cname ) =~ s/\Arm_orbit_|_f32\z//gxms;
    my @arg_names = map { ( split /:/xms, $_ )[0] } @{$args};
    my $meta      = [ $plain_name, \@arg_names, \@input_shapes, $single, $layout, $fields ];
    my $plain     = plain_caller( $cname, \@types, $out_type, $args, $single, $layout, $fields );
    return sub {
        return measured_call( $meta, @_ )
            if @_ == @{$args}
            && Math::RiceMath::Orbit::Measured::any_measured( \@_, \@input_shapes );
        return $plain->( \@input_shapes, @_ );
    };
}

## no critic (Subroutines::ProhibitManyArgs) -- Internal factory matches the function table metadata.
sub plain_caller {
    my ( $cname, $types, $out_type, $args, $single, $layout, $fields ) = @_;
    my $array  = $layout && exists $shapes{$layout};
    my $result = $layout ? __PACKAGE__ . '::' . $layout . ( $single ? 'F32' : q{} ) : undef;
    return sub {
        my ( $input_shapes, @values ) = @_;
        my $call
            = instance()
            ->function(
            $cname => [ @{$types}, $out_type, 'record(Math::RiceMath::Orbit::FFI::Detail)*' ] =>
                'sint32' );
        croak(
            Math::RiceMath::Orbit::Error::InvalidInput->new( message => 'Wrong argument count' ) )
            if @values != @{$args};
        my @buffers = marshal( \@values, $input_shapes, $single );
        my $detail  = Math::RiceMath::Orbit::FFI::Detail->new;
        my $out     = $array ? [ (0) x width($layout) ] : $layout ? $result->new : 0;
        my $status  = $call->call( @values, $layout ? $out : \$out, $detail );
        Math::RiceMath::Orbit::Error->throw($detail) if $status;
        return array_result( $out, $layout )         if $array;
        return $layout ? { map { $_ => $out->$_() } @{$fields} } : $out;
    };
}

my @tle_numbers = qw(epoch_day ndot nddot bstar inclination raan eccentricity arg_perigee
    mean_anomaly mean_motion);
my @tle_integers = qw(satnum epoch_year ephemeris_type element_number rev_number);

sub invalid_input {
    my (@args) = @_;
    return Math::RiceMath::Orbit::Error::InvalidInput->new(@args);
}

sub text_bytes {
    my ( $line, $name ) = @_;
    croak invalid_input( message => "$name must be a string" )
        if !defined $line || ref $line;
    my $bytes = "$line";
    utf8::encode($bytes);
    return $bytes;
}

sub tle_checksum {
    my ($line) = @_;
    my $bytes = text_bytes( $line, 'line' );
    my $call
        = instance()
        ->function( rm_orbit_tle_checksum =>
            [ 'string', 'uint64', 'uint8*', 'record(Math::RiceMath::Orbit::FFI::Detail)*' ] =>
            'sint32' );
    my $detail = Math::RiceMath::Orbit::FFI::Detail->new;
    my $out    = 0;
    my $status = $call->call( $bytes, length $bytes, \$out, $detail );
    Math::RiceMath::Orbit::Error->throw($detail) if $status;
    return $out;
}

sub parse_tle {
    my ( $line1, $line2 ) = @_;
    my $line_one = text_bytes( $line1, 'line1' );
    my $line_two = text_bytes( $line2, 'line2' );
    my $call     = instance()->function(
        rm_orbit_parse_tle => [
            'string', 'uint64', 'string', 'uint64',
            'record(Math::RiceMath::Orbit::FFI::Tle)*',
            'record(Math::RiceMath::Orbit::FFI::Detail)*'
        ] => 'sint32'
    );
    my $detail = Math::RiceMath::Orbit::FFI::Detail->new;
    my $out    = Math::RiceMath::Orbit::FFI::Tle->new;
    my $status
        = $call->call( $line_one, length $line_one, $line_two, length $line_two, $out, $detail );
    Math::RiceMath::Orbit::Error->throw($detail) if $status;
    my %tle = map { $_ => $out->$_() } @tle_integers, @tle_numbers;
    $tle{classification} = chr $out->classification;
    my $designator = join q{}, map {chr} @{ $out->designator };
    $designator =~ s/\s+\z//xms;
    $tle{designator} = $designator;
    return \%tle;
}

sub sgp4_init {
    my ( $tle, $gravity ) = @_;
    $gravity //= 'wgs72';
    my %codes = ( wgs72 => 0, wgs84 => 1 );
    croak invalid_input( message => 'Expected a TLE hash' )
        if ref $tle ne 'HASH';
    croak invalid_input( message => 'gravity must be wgs72 or wgs84' )
        if ref $gravity || !exists $codes{$gravity};
    my @missing = grep { !defined $tle->{$_} } @tle_integers, @tle_numbers, 'classification',
        'designator';
    croak invalid_input(
        message => 'Incomplete TLE hash: ' . join q{,},
        @missing
    ) if @missing;
    my $input = Math::RiceMath::Orbit::FFI::Tle->new(
        ( map { $_ => $tle->{$_} } @tle_integers, @tle_numbers ),
        classification => ord $tle->{classification},
        designator     => [ unpack 'C8', sprintf '%-8.8s', $tle->{designator} ],
    );
    my $call = instance()->function(
        rm_orbit_sgp4_init => [
            'record(Math::RiceMath::Orbit::FFI::Tle)*',
            'sint32',
            'record(Math::RiceMath::Orbit::FFI::Sgp4)*',
            'record(Math::RiceMath::Orbit::FFI::Detail)*'
        ] => 'sint32'
    );
    my $detail = Math::RiceMath::Orbit::FFI::Detail->new;
    my $out    = Math::RiceMath::Orbit::FFI::Sgp4->new;
    my $status = $call->call( $input, $codes{$gravity}, $out, $detail );
    Math::RiceMath::Orbit::Error->throw($detail) if $status;
    return bless { words => [ @{ $out->words } ] }, 'Math::RiceMath::Orbit::Sgp4';
}
1;
__END__

=head1 NAME

Math::RiceMath::Orbit::FFI - Internal Platypus loader and C records

=cut
