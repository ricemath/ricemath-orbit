package main;
use 5.020;
use strict;
use warnings;
use FindBin qw($Bin);
use lib "$Bin/lib";
require Test2::V0;
Test2::V0->import();
require Replay;

# Given no results variable, when the replay starts, then it names the missing variable.
{
    local $ENV{RICEMATH_ORBIT_RESULTS} = undef;
    like(
        dies( sub { Replay::read_replay() } ),
        qr/RICEMATH_ORBIT_RESULTS/xms,
        'missing results variable is fatal'
    );
}

# Given native rows, when every public sub runs, then status, bits and detail match.
my ( $rows,        $end )  = Replay::read_replay();
my ( $differences, %seen ) = (0);
for my $row ( @{$rows} ) {
    $seen{ $row->{precision} }{ $row->{name} }++;
    my $difference = Replay::compare_row($row);
    next              if !defined $difference;
    note($difference) if $differences < 10;
    $differences++;
}
note( scalar( @{$rows} ) . " replayed lines; $differences differences" );
is( $differences, 0, 'all native statuses, result bits and detail fields match' );

# Given the file, when counted, then END and coverage agree for both precisions.
is( scalar @{$rows}, $end, 'R count equals END' );
ok( $end > 0, 'reference contains rows' );
my @names = Replay::names();
for my $precision (qw(f64 f32)) {
    is( [ sort keys %{ $seen{$precision} // {} } ],
        [ sort @names ],
        "$precision covers every function"
    );
}

# Given a nested error, when its position changes, then the comparison detects it.
my ($nested) = grep { $_->{status} == 1 } @{$rows};
ok( defined $nested, 'reference includes a nested input error' );
if ($nested) {
    my %wrong = ( %{$nested}, status => 513 );
    ok( defined Replay::compare_row( \%wrong ), 'wrong error position is rejected' );
}
my %wrong_bits = ( %{ $rows->[0] }, outputs => '-' );
ok( defined Replay::compare_row( \%wrong_bits ), 'missing result bits are rejected' );
my %wrong_field = ( %{$nested}, field => 'wrong_field' );
ok( defined Replay::compare_row( \%wrong_field ), 'wrong detail field is rejected' );
done_testing();
1;
