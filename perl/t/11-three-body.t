package main;
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
use lib "$Bin/../lib";
require Test2::V0;
Test2::V0->import();
plan( skip_all => 'repository checkout required' ) if !-e "$Bin/../../.git";
require Math::RiceMath::Orbit;
Math::RiceMath::Orbit->import(
    qw(cr3bp_mass_ratio cr3bp_mass_ratio_f32 cr3bp_angular_rate cr3bp_time_to_si
        cr3bp_time_from_si cr3bp_to_si cr3bp_from_si cr3bp_acceleration jacobi_constant
        lagrange_points state_transition_matrix propagate_covariance
        propagate_covariance_with_noise)
);

# Given the three-body and covariance functions, when they run on the rows of
# tests/data/three_body.tsv, then each value is within 64 eps of the oracle.
my $eps = 2.220446049250313e-16;
my @cov = (0) x 36;
@cov[ 0, 7, 14, 21, 28, 35 ] = ( 1e-6, 2e-6, 1.5e-6, 1e-12, 3e-12, 2e-12 );
@cov[ 3, 18 ]                = ( 3e-10, 3e-10 );
@cov[ 10, 25 ]               = ( -5e-10, -5e-10 );

sub rows {
    my $path = "$Bin/../../tests/data/three_body.tsv";
    open my $handle, '<', $path or croak "Cannot open $path: $!";
    my @lines = grep { !/\A\#/xms } <$handle>;
    close $handle or croak "Cannot close $path: $!";
    shift @lines;
    chomp @lines;
    return map { [ split /\t/xms, $_ ] } @lines;
}

sub value {
    my ( $name, $variant, @a ) = @_;
    my $state = { r => [ @a[ 0 .. 2 ] ], v => [ @a[ 3 .. 5 ] ] };
    my $first = substr $variant, 0, 1;
    my $at    = $first =~ /\d/xms ? 6 * $first + substr( $variant, -1 ) : 0;
    my $cov   = { m => [@cov] };
    return lagrange_points( $a[0] )->{ 'l' . substr $variant, 1, 1 }[0]
        if $name eq 'lagrange_points';
    if ( $name eq 'jacobi_constant' ) {
        return jacobi_constant( lagrange_points( $a[0] )->{ 'l' . substr $variant, 1, 1 },
            [ 0, 0, 0 ], $a[0] )
            if $first eq 'L';
        return jacobi_constant( [ @a[ 0 .. 2 ] ], [ @a[ 3 .. 5 ] ], $a[6] );
    }
    return cr3bp_acceleration( [ @a[ 0 .. 2 ] ], [ @a[ 3 .. 5 ] ], $a[6] )->[$first]
        if $name eq 'cr3bp_acceleration';
    return state_transition_matrix( $state, @a[ 6, 7 ] )->{m}[$at]
        if $name eq 'state_transition_matrix';
    return propagate_covariance( $state, $cov, @a[ 6, 7 ] )->{m}[$at]
        if $name eq 'propagate_covariance';
    return propagate_covariance_with_noise( $state, $cov, { m => [@cov] }, @a[ 6, 7 ] )->{m}[$at]
        if $name eq 'propagate_covariance_with_noise';
    if ( $name =~ /\Acr3bp_(to|from)_si\z/xms ) {
        my $out
            = $name eq 'cr3bp_to_si'
            ? cr3bp_to_si( $state, @a[ 6, 7 ] )
            : cr3bp_from_si( $state, @a[ 6, 7 ] );
        return [ @{ $out->{r} }, @{ $out->{v} } ]->[$first];
    }
    my %plain = (
        cr3bp_mass_ratio   => \&cr3bp_mass_ratio,
        cr3bp_angular_rate => \&cr3bp_angular_rate,
        cr3bp_time_to_si   => \&cr3bp_time_to_si,
        cr3bp_time_from_si => \&cr3bp_time_from_si,
    );
    croak "unknown function $name" if !$plain{$name};
    return $plain{$name}->( @a[ 0, 1 ] );
}

my ( $count, $bad ) = ( 0, 0 );
for my $row ( rows() ) {
    my ( $name, $variant, @rest ) = @{$row};
    my $scale  = pop @rest;
    my $oracle = pop @rest;
    my @a      = map { $_ eq q{-} ? 0 : $_ } @rest[ 0 .. 7 ];
    my $bound  = $name =~ /\A(?:state_|propagate_)/xms ? $scale : abs $oracle;
    $bound = abs($oracle) > 1 ? abs $oracle : 1 if $name =~ /\A(?:lagrange|jacobi|cr3bp_acc)/xms;
    my $got = value( $name, $variant, @a );
    $bad++ if abs( $got - $oracle ) > 64 * $eps * $bound;
    $count++;
}
cmp_ok( $count, '>', 500, 'rows replayed' );
is( $bad, 0, 'every row is within 64 eps' );

# Given an invalid input, when the call runs, then it stops with the argument named.
my $error = dies( sub { cr3bp_mass_ratio( 1, 2 ) } );
like( $error, qr/m2/xms, 'the error names m2' );
is( cr3bp_mass_ratio_f32( 1, 1 ), 0.5, 'single precision twin' );
done_testing();
1;
