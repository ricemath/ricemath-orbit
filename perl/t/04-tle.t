package main;
use 5.020;
use strict;
use warnings;
use FindBin qw($Bin);
use Carp    qw(croak);
require Test2::V0;
Test2::V0->import();
plan( skip_all => 'repository checkout required' ) if !-e "$Bin/../../.git";
require Math::RiceMath::Orbit;
Math::RiceMath::Orbit->import(qw(tle_checksum parse_tle sgp4_init));

# The reference file is read in place from tests/data/.
my $path = "$Bin/../../tests/data/tle.tsv";
open my $handle, '<', $path or croak "Cannot open $path: $!";
my @lines = <$handle>;
chomp @lines;
my @rows = map { [ split /\t/xms, $_, -1 ] } grep { !/^\#/xms } @lines;
close $handle or croak "Cannot close $path: $!";
my @names
    = qw(epoch_day ndot nddot bstar eccentricity inclination raan arg_perigee mean_anomaly mean_motion);

# Given the reference lines, when summed, then each checksum equals the reference.
for my $row ( grep { $_->[0] eq 'tle_checksum' } @rows ) {
    is( tle_checksum( $row->[2] ), $row->[3], "checksum $row->[2]" );
}

# Given the reference pairs, when parsed, then fields agree at 2.3e-16 relative or the named error rises.
my $near_earth;
for my $row ( grep { $_->[0] eq 'parse_tle' } @rows ) {
    if ( $row->[1] ne q{-} ) {
        my $error = dies( sub { parse_tle( $row->[2], $row->[3] ) } );
        isa_ok( $error, ['Math::RiceMath::Orbit::Error::InvalidInput'], "error for $row->[1]" );
        next;
    }
    my @want = @{$row}[ 4 .. $#{$row} ];
    my $got  = parse_tle( $row->[2], $row->[3] );
    is( $got->{satnum} + 0,         $want[0] + 0,  'satnum' );
    is( $got->{epoch_year} + 0,     $want[1] + 0,  'epoch_year' );
    is( $got->{rev_number} + 0,     $want[12] + 0, 'rev_number' );
    is( $got->{element_number} + 0, $want[13] + 0, 'element_number' );
    for my $i ( 0 .. $#names ) {
        my $value = $got->{ $names[$i] };
        ok( abs( $value - $want[ 2 + $i ] ) <= 2.3e-16 * abs( $want[ 2 + $i ] ), $names[$i] );
    }
    $near_earth //= $got if $got->{mean_motion} >= 11.0;
}

# Given a near-Earth set, when started, then a model returns; bad input raises the error class.
isa_ok( sgp4_init( $near_earth, 'wgs84' ), ['Math::RiceMath::Orbit::Sgp4'], 'model' );
isa_ok(
    dies( sub { sgp4_init( { %{$near_earth}, eccentricity => 1.5 } ) } ),
    ['Math::RiceMath::Orbit::Error::InvalidInput'],
    'bad eccentricity'
);
isa_ok(
    dies( sub { sgp4_init( $near_earth, 'mars' ) } ),
    ['Math::RiceMath::Orbit::Error::InvalidInput'],
    'bad gravity'
);
isa_ok(
    dies( sub { parse_tle( '1 x', '2 y' ) } ),
    ['Math::RiceMath::Orbit::Error::InvalidInput'],
    'short lines'
);
done_testing();
1;
