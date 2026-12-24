package Math::RiceMath::Orbit::Measured;
use 5.020;
use strict;
use warnings;
use Carp         qw(carp croak);
use Scalar::Util qw(blessed looks_like_number);
use Math::RiceMath::Orbit::Error;

# Names of the functions that take measured inputs; the C library has a propagate export for each.
my @in_scope = qw(
    true_from_eccentric eccentric_from_true mean_from_eccentric true_from_hyperbolic
    hyperbolic_from_true mean_from_hyperbolic eccentric_from_mean hyperbolic_from_mean
    true_from_parabolic_mean parabolic_mean_from_true true_from_mean time_of_flight true_at_time
    stumpff_c2 stumpff_c3 flight_path_angle radius_at_true speed_at_true true_at_radius
    classical_to_state equinoctial_to_state classical_to_delaunay delaunay_to_classical
    mean_longitude_from_true eccentric_longitude_from_mean true_longitude_from_mean j2_rates
    nodal_period apsidal_period sun_synchronous_inclination sun_synchronous_semi_major_axis
    hohmann bielliptic plane_change combined_plane_change departure_delta_v
    rendezvous_phase_angle universal_anomaly propagate_j2_secular phasing
);
my %in_scope = map { $_ => 1 } @in_scope;

sub bad {
    my ($message) = @_;
    croak( Math::RiceMath::Orbit::Error::InvalidInput->new( message => $message ) );
}

sub supported {
    my ($name) = @_;
    return $in_scope{$name} ? 1 : 0;
}

# A plain number passes the numeric check and is never inspected as a record.
sub plain_number {
    my ($value) = @_;
    return defined $value && !ref $value && looks_like_number($value);
}

sub check_object {
    my ( $value, $label ) = @_;
    return if !blessed $value;
    my $class = ref $value;
    return if $class !~ /Uncertain/xms;
    return bad( "$label is a $class object; its correlations would be lost. "
            . 'Pass { value => ..., std_dev => ... } records and use the returned gradient '
            . 'for correlated inputs' );
}

# Given one argument slot, return (value, std_dev) after validation.
sub measured_pair {
    my ( $item, $label ) = @_;
    check_object( $item, $label );
    return ( $item, 0 ) if plain_number($item);
    bad("$label must be a number or a { value, std_dev } record")
        if ref $item ne 'HASH';
    check_object( $item->{value},   $label );
    check_object( $item->{std_dev}, $label );
    my ( $value, $dev ) = @{$item}{qw(value std_dev)};
    bad("$label.value must be a number")                   if !plain_number($value);
    bad("$label.std_dev is required and must be a number") if !plain_number($dev);
    my $infinity = 9**9**9;
    bad("$label.std_dev must be finite and not negative")
        if $dev != $dev || $dev < 0 || $dev == $infinity;
    return ( $value, $dev );
}

# True when some argument is not a plain number (or a plain record of numbers).
sub any_measured {
    my ( $args, $shapes_of ) = @_;
    for my $index ( 0 .. $#{$args} ) {
        my $item = $args->[$index];
        next     if plain_number($item);
        return 1 if blessed $item;
        my $reftype = ref $item;
        next if !$reftype;
        if ( $shapes_of->[$index] ) {
            my @leaves
                = $reftype eq 'HASH'  ? values %{$item}
                : $reftype eq 'ARRAY' ? @{$item}
                :                       ();
            for my $leaf (@leaves) {
                return 1 if blessed $leaf || ref $leaf eq 'HASH';
                return 1 if ref $leaf eq 'ARRAY' && grep { ref $_ } @{$leaf};
            }
            next;
        }
        return 1;
    }
    return 0;
}

# Flatten the arguments in plain order. Returns value, deviation and label lists and the exact revs.
sub flatten {
    my ( $args, $names, $shapes_of, $fields_of ) = @_;
    my ( @values, @devs, @labels, $revs );
    my $add = sub {
        my ( $item, $label ) = @_;
        my ( $v,    $d )     = measured_pair( $item, $label );
        push @values, $v;
        push @devs,   $d;
        push @labels, $label;
        return;
    };
    for my $index ( 0 .. $#{$args} ) {
        my ( $name, $item ) = ( $names->[$index], $args->[$index] );
        if ( $name eq 'revs' ) {
            bad('revs must be an exact number, not a measured record')
                if !plain_number($item);
            $revs = $item;
            next;
        }
        if ( !$shapes_of->[$index] ) {
            $add->( $item, $name );
            next;
        }
        bad("$name must be a hash of fields") if ref $item ne 'HASH';
        for my $field ( @{ $fields_of->[$index] } ) {
            my ( $key, $size ) = split /:/xms, $field;
            if ($size) {
                my $list = $item->{$key};
                bad("$name.$key needs $size values") if ref $list ne 'ARRAY' || @{$list} != $size;
                $add->( $list->[$_], "$name.$key\[$_]" ) for 0 .. $size - 1;
            }
            else {
                $add->( $item->{$key}, "$name.$key" );
            }
        }
    }
    return ( \@values, \@devs, \@labels, $revs );
}

# Build the result from the flat C output. $group->(list, is_rows) groups a flat list into the
# output structure of the function.
sub result {
    my ( $name,   $raw,  $labels, $outputs, $group ) = @_;
    my ( $values, $devs, $notes,  $grad ) = @{$raw}{qw(value std_dev note gradient)};
    my ( %reason, %near_limit );
    my $count = @{$values};
    my $width = @{$labels};
    my @rows  = map { [ @{$grad}[ $_ * $width .. $_ * $width + $width - 1 ] ] } 0 .. $count - 1;
    for my $k ( 0 .. $count - 1 ) {
        my $kind = $notes->[$k] % 256;
        my $out  = $outputs->[$k];
        if ( $kind == 2 ) {
            $reason{$out} = 'unavailable: a jump at a seam is larger than the safe step';
            $values->[$k] = undef;
            $devs->[$k]   = undef;
            $rows[$k]     = undef;
        }
        elsif ( $kind == 1 ) {
            my $at = int( $notes->[$k] / 256 ) - 1;
            $near_limit{$out} = $at >= 0 ? $labels->[$at] : 'input';
        }
    }
    if ( $count == keys %reason ) {
        croak(
            Math::RiceMath::Orbit::Error::NoValue->new(
                message => "$name: no output is available ("
                    . join( q{, }, sort keys %reason ) . ')'
            )
        );
    }
    for my $out ( sort keys %near_limit ) {
        carp "near_limit: $name input $near_limit{$out} is within two standard deviations "
            . "of a limit (output $out)";
    }
    my %result = (
        value    => $group->( $values, 0 ),
        std_dev  => $group->( $devs,   0 ),
        gradient => $group->( \@rows,  1 ),
    );
    $result{near_limit}  = {%near_limit} if %near_limit;
    $result{unavailable} = {%reason}     if %reason;
    return \%result;
}
1;
__END__

=head1 NAME

Math::RiceMath::Orbit::Measured - Measured-number helpers for Math::RiceMath::Orbit

=head1 DESCRIPTION

Internal helpers. They check C<<< { value => ..., std_dev => ... } >>> records, flatten them in
plain argument order, and shape the result of the C propagate calls into C<<< value >>>,
C<<< std_dev >>> and C<<< gradient >>> with C<<< undef >>> and a reason map for unavailable outputs.

=cut
