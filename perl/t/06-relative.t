package main;
use 5.020;
use strict;
use warnings;
use FindBin qw($Bin);
use Carp    qw(croak);
require Test2::V0;
Test2::V0->import();
plan( skip_all => 'repository checkout required' )
    if !-e "$Bin/../../.git" && !$ENV{RICEMATH_ORBIT_RESULTS};
require Math::RiceMath::Orbit;

# Given tests/data/relative.tsv (read in place), when each row runs, then it is within k * eps * scale of
# the oracle, or throws the named error class. The bound is the one of tests/relative.rs.
my $eps = 2.220446049250313e-16;
sub value_of {
    my ( $function, $variant, @a ) = @_;
    my $call = Math::RiceMath::Orbit->can($function) or croak "no $function";
    my @d    = split //xms, $variant;
    my $pair = sub { return { r => [ @a[ 2 .. 4 ] ], v => [ @a[ 5 .. 7 ] ] } };
    if ( $function eq 'cw_state_transition' ) { return $call->(@a)->[ $d[0] ][ $d[1] ]; }
    if ( $function eq 'cw_propagate' ) {
        my $s = $call->( $pair->(), @a[ 0, 1 ] );
        return [ @{ $s->{r} }, @{ $s->{v} } ]->[ $d[0] ];
    }
    if ( $function eq 'cw_two_impulse' ) {
        my $s = $call->( $pair->(), @a[ 0, 1 ] );
        return $s->{ $variant =~ /\Adv1/xms ? 'v1' : 'v2' }[ $d[3] ];
    }
    return $call->(@a);
}
my $path = "$Bin/../../tests/data/relative.tsv";
open my $fh, '<', $path or croak "Cannot open $path: $!";
my ( $rows, $errors ) = ( 0, 0 );
my $header = 0;
while ( my $line = <$fh> ) {
    chomp $line;
    next if $line =~ /\A\#/xms;
    if ( !$header++ ) { next; }
    my @f = split /\t/xms, $line, -1;
    my @a = map { $_ eq 'inf' ? 9**9**9 : $_ eq '-inf' ? -9**9**9 : $_ } grep { $_ ne q{-} } @f[ 2 .. 9 ];
    $rows++;
    if ( $f[10] eq q{-} ) {
        my $got = value_of( $f[0], $f[1], @a );
        ok( abs( $got - $f[11] ) <= $f[13] * $eps * $f[12], "$f[0] $f[1] row" )
            or diag($line);
    }
    else {
        $errors++;
        my $want = $f[10] eq q{!} ? 'NoValue' : 'InvalidInput';
        my $e = dies( sub { value_of( $f[0], $f[1], @a ) } );
        isa_ok( $e, ["Math::RiceMath::Orbit::Error::$want"], "$f[0] $f[1] error" );
    }
}
close $fh or croak "Cannot close $path: $!";
ok( $rows > 500 && $errors > 10, 'row counts' );

# Given a negative acceleration, when the call runs, then the error names the argument.
my $error = dies( sub { Math::RiceMath::Orbit::constant_acceleration_time( 1.0, -1.0 ) } );
isa_ok( $error, ['Math::RiceMath::Orbit::Error::InvalidInput'] );
is( $error->field, 'a', 'field names the argument' );
done_testing();
1;
