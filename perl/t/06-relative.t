package main;
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
use lib "$Bin/../lib";
require Test2::V0;
Test2::V0->import();
require Math::RiceMath::Orbit;

# Given the reference rows of tests/data/relative.tsv, when each function runs, then the
# result is inside k * eps * scale of the reference, as in tests/relative.rs.
my $path = "$Bin/../../tests/data/relative.tsv";
plan( skip_all => 'reference file not found' ) if !-f $path;
my %function = (
    hill_drift_per_orbit                => \&Math::RiceMath::Orbit::hill_drift_per_orbit,
    hill_drift_rate                     => \&Math::RiceMath::Orbit::hill_drift_rate,
    edelbaum_delta_v                    => \&Math::RiceMath::Orbit::edelbaum_delta_v,
    edelbaum_start_yaw                  => \&Math::RiceMath::Orbit::edelbaum_start_yaw,
    constant_acceleration_time          => \&Math::RiceMath::Orbit::constant_acceleration_time,
    oberth_excess_speed                 => \&Math::RiceMath::Orbit::oberth_excess_speed,
    ground_track_shift                  => \&Math::RiceMath::Orbit::ground_track_shift,
    repeat_ground_track_semi_major_axis =>
        \&Math::RiceMath::Orbit::repeat_ground_track_semi_major_axis,
);
my $eps = 2.220446049250313e-16;

# Run one row; give the picked number or the thrown error object.
sub run_row {
    my ( $name, $variant, @a ) = @_;
    my @digit = map { ord($_) - ord('0') } split //xms, $variant;
    my $state = { r => [ @a[ 2 .. 4 ] ], v => [ @a[ 5 .. 7 ] ] };
    my $got   = eval {
        if ( $name eq 'cw_state_transition' ) {
            Math::RiceMath::Orbit::cw_state_transition( $a[0], $a[1] )->[ $digit[0] ][ $digit[1] ];
        }
        elsif ( $name eq 'cw_propagate' ) {
            my $s = Math::RiceMath::Orbit::cw_propagate( $state, $a[0], $a[1] );
            [ @{ $s->{r} }, @{ $s->{v} } ]->[ $digit[0] ];
        }
        elsif ( $name eq 'cw_two_impulse' ) {
            my $s = Math::RiceMath::Orbit::cw_two_impulse( $state, $a[0], $a[1] );
            $s->{ $variant =~ /\Adv1/xms ? 'v1' : 'v2' }->[ $digit[3] ];
        }
        else {
            $function{$name}->(@a);
        }
    };
    return ( $got, $@ );
}

## no critic (InputOutput::RequireBriefOpen) -- Read the small reference file once.
open my $file, '<', $path or croak "Cannot open $path: $!";
my ( %rows, %errors, $worst_bad, @bad );
while ( my $line = <$file> ) {
    chomp $line;
    next if $line =~ /\A\#/xms || $line =~ /\Afunction\t/xms;
    my @f = split /\t/xms, $line;
    my ( $name, $variant, @cells ) = @f[ 0 .. 9 ];
    my ( $error, $oracle, $scale, $k ) = @f[ 10 .. 13 ];
    my @a = map { $_ eq q{-} ? () : ( $_ + 0 ) } @cells;
    my ( $got, $thrown ) = run_row( $name, $variant, @a );
    $rows{$name}++;

    if ( $error eq q{-} ) {
        if ( !defined $got || abs( $got - $oracle ) > $k * $eps * $scale ) {
            push @bad, $line;
        }
        next;
    }
    $errors{$name}++;
    my $expected_class
        = $error eq q{!}
        ? 'Math::RiceMath::Orbit::Error::NoValue'
        : 'Math::RiceMath::Orbit::Error::InvalidInput';
    my $matches = ref $thrown && $thrown->isa($expected_class);
    $matches &&= $error eq q{!} || $thrown->field eq $error;
    push @bad, $line if !$matches;
}
close $file or croak "Cannot close $path: $!";
is( \@bad, [], 'every reference row agrees within its tolerance and every error row throws' );
is( scalar keys %rows, 11, 'all 11 functions have rows' );
for my $name ( sort keys %rows ) {
    ok( $errors{$name}, "$name has an invalid-input row" );
}

# Given the single-precision twins, when called with valid inputs, then they agree to float digits.
my $double = Math::RiceMath::Orbit::edelbaum_delta_v( 7.726, 3.0747, 0.4974188368183839 );
my $single = Math::RiceMath::Orbit::edelbaum_delta_v_f32( 7.726, 3.0747, 0.4974188368183839 );
ok( abs( $single - $double ) < 1e-5 * abs $double, 'edelbaum_delta_v_f32 agrees to float digits' );
my $matrix = Math::RiceMath::Orbit::cw_state_transition_f32( 0.00113, 1700.0 );
is( scalar @{$matrix}, 6, 'f32 matrix has 6 rows' );

# Given an invalid mean motion, when the function runs, then the error names it.
my $failure = eval { Math::RiceMath::Orbit::cw_state_transition( 0.0, 100.0 ) } // $@;
ok( ref $failure && $failure->isa('Math::RiceMath::Orbit::Error::InvalidInput'),
    'invalid n throws' );
is( $failure->field, 'n', 'the error names n' );

done_testing();
1;
