package main;
use 5.020;
use strict;
use warnings;
use Carp       qw(croak);
use File::Temp qw(tempdir);
require Test2::V0;
Test2::V0->import();
require Math::RiceMath::Orbit;

# Given native Rust reference results, when each wrapper runs, then its bits match.
# Reference values come from one Rust fixture_results run, plus the vector probe below.
my @names
    = qw(true_from_eccentric eccentric_from_true mean_from_eccentric true_from_hyperbolic hyperbolic_from_true mean_from_hyperbolic eccentric_from_mean hyperbolic_from_mean true_from_parabolic_mean parabolic_mean_from_true true_from_mean stumpff_c2 stumpff_c3 classical_to_state state_to_classical equinoctial_to_state state_to_equinoctial classical_to_equinoctial equinoctial_to_classical propagate j2_rates hohmann bielliptic plane_change combined_plane_change universal_anomaly sun_synchronous_inclination lambert classical_to_delaunay delaunay_to_classical flight_path_angle radius_at_true speed_at_true true_at_radius mean_longitude_from_true eccentric_longitude_from_mean true_longitude_from_mean nodal_period apsidal_period sun_synchronous_semi_major_axis time_of_flight true_at_time lambert_multi lambert_min_energy lambert_parabolic_time departure_delta_v phasing rendezvous_phase_angle propagate_j2_secular add sub scale dot cross norm);
my @part3
    = qw(classical_to_state state_to_classical equinoctial_to_state state_to_equinoctial classical_to_equinoctial equinoctial_to_classical propagate universal_anomaly lambert classical_to_delaunay delaunay_to_classical flight_path_angle radius_at_true speed_at_true true_at_radius mean_longitude_from_true eccentric_longitude_from_mean true_longitude_from_mean lambert_multi lambert_min_energy lambert_parabolic_time propagate_j2_secular add sub scale dot cross norm);
my %wanted = map { ( $_ => 1, "${_}_f32" => 1 ) } @part3;
my %shapes = (
    Classical   => [qw(p e i raan argp nu)],
    Equinoctial => [qw(p f g h k l)],
    Delaunay    => [qw(big_l big_g big_h l g h)],
    State       => [qw(r v)],
    Lambert     => [qw(v1 v2)],
    Pair        => [qw(axis time)],
    Vector      => [],
);
my %in = (
    classical_to_state       => 'Classical',
    classical_to_delaunay    => 'Classical',
    classical_to_equinoctial => 'Classical',
    propagate_j2_secular     => 'Classical',
    equinoctial_to_state     => 'Equinoctial',
    equinoctial_to_classical => 'Equinoctial',
    state_to_classical       => 'State',
    state_to_equinoctial     => 'State',
    propagate                => 'State',
    delaunay_to_classical    => 'Delaunay',
);
my %out = (
    classical_to_state       => 'State',
    equinoctial_to_state     => 'State',
    propagate                => 'State',
    state_to_classical       => 'Classical',
    equinoctial_to_classical => 'Classical',
    delaunay_to_classical    => 'Classical',
    propagate_j2_secular     => 'Classical',
    classical_to_equinoctial => 'Equinoctial',
    state_to_equinoctial     => 'Equinoctial',
    classical_to_delaunay    => 'Delaunay',
    lambert                  => 'Lambert',
    lambert_multi            => 'Lambert',
    lambert_min_energy       => 'Pair',
    add                      => 'Vector',
    sub                      => 'Vector',
    scale                    => 'Vector',
    cross                    => 'Vector',
);

sub input_record {
    my ( $shape, $values ) = @_;
    my @fields = @{ $shapes{$shape} };
    return { map { $_ => ( $shape eq 'State' ? [ splice @{$values}, 0, 3 ] : shift @{$values} ) }
            @fields };
}
my ( %count, %seen );

sub replay_orbits {
    my $path = $ENV{RICEMATH_ORBIT_RESULTS} // 'target/perl/fixture_results.tsv';
## no critic (InputOutput::RequireBriefOpen) -- Stream Rust reference rows without retaining the table.
    open my $refs, '<', $path or croak "Cannot open $path: $!";
    while ( my $line = <$refs> ) {
        my ( $tag, $type, $number, $case, $input, $output, $status ) = split /\t/xms, $line;
        next if $tag ne 'R' || $status || $number >= 49;
        my $base = $names[$number];
        my $name = $base . ( $type eq 'f32' ? '_f32' : q{} );
        next if !$wanted{$name} || ( $count{$name} // 0 ) >= 2 || $seen{"$name:$input"}++;
        my @args = map { unpack 'd>', pack 'H*', $_ } split /,/xms, $input;
        unshift @args, input_record( $in{$base}, \@args ) if $in{$base};
        if ( $base =~ /\Alambert/xms ) {
            @args = ( [ splice @args, 0, 3 ], [ splice @args, 0, 3 ], @args );
        }
        my $got = Math::RiceMath::Orbit->can($name)->(@args);
        my @got
            = $out{$base}
            ? map { ref $_ ? @{$_} : $_ } @{$got}{ @{ $shapes{ $out{$base} } } }
            : ($got);
        my @want   = map { unpack 'd>', pack 'H*', $_ } split /,/xms, $output;
        my $format = $type eq 'f32' ? 'f' : 'd';
        is( [ map { unpack 'H*', pack $format, $_ } @got ],
            [ map { unpack 'H*', pack $format, $_ } @want ],
            "$name Rust bits $case"
        );
        $count{$name}++;
    }
    close $refs or croak "Cannot close $path: $!";
    return;

}

sub replay_vectors {

    # Compile a direct core probe: two distinct inputs for all vector helpers in both precisions.
    my $tmp = tempdir( CLEANUP => 1 );
    {
        open my $source, '>', "$tmp/probe.rs" or croak "Cannot create probe: $!";
        print {$source} <<'RUST' or croak "Cannot write probe: $!";
use ricemath_orbit::vector::*;
macro_rules! probes { ($t:ty, $tag:expr) => {
    for (a,b,s) in [([1.25,2.5,-3.0],[-0.5,4.0,1.0],0.75), ([0.125,-4.0,2.0],[3.0,0.5,-1.0],-2.0)] {
        let a:[$t;3]=a; let b:[$t;3]=b; let s:$t=s;
        for (name,args,values) in [
            ("add", [a.to_vec(),b.to_vec()].concat(),add(a,b).to_vec()),
            ("sub", [a.to_vec(),b.to_vec()].concat(),sub(a,b).to_vec()),
            ("scale", [vec![s],a.to_vec()].concat(),scale(s,a).to_vec()),
            ("dot", [a.to_vec(),b.to_vec()].concat(),vec![dot(a,b)]),
            ("cross", [a.to_vec(),b.to_vec()].concat(),cross(a,b).to_vec()),
            ("norm", a.to_vec(),vec![norm(a)])] {
            println!("{} {} {} {}",name,$tag,args.iter().map(|x|x.to_string()).collect::<Vec<_>>().join(","),values.iter().map(|x|format!("{:x}",x.to_bits())).collect::<Vec<_>>().join(","));
        }
    }
}; }
fn main() { probes!(f64, "d>"); probes!(f32, "f>"); }
RUST
        close $source or croak "Cannot close probe: $!";
    }
    my @deps = grep {-d} glob 'target/release/{deps,build/*/*/out}';
    my ($rlib) = (
        'target/release/libricemath_orbit.rlib',
        map { glob "$_/libricemath_orbit-*.rlib" } @deps
    );
    if ( !-f $rlib ) {
        ($rlib) = map { glob "$_/libricemath_orbit-*.rlib" } @deps;
    }
    is( system(
            'rustc', '--edition=2024', '--crate-name=probe', "$tmp/probe.rs", '--extern',
            "ricemath_orbit=$rlib", ( map { ( '-L', "dependency=$_" ) } @deps ),
            '-o', "$tmp/probe"
        ),
        0,
        'Rust vector probe builds'
    );
    open my $probe, '-|', "$tmp/probe" or croak "Cannot run probe: $!";
    my @lines = <$probe>;
    close $probe or croak "Probe failed: $!";
    for my $line (@lines) {
        chomp $line;
        my ( $base, $format, $input, $output ) = split /[ ]/xms, $line;
        my @args = split /,/xms, $input;
        my $s    = $base eq 'scale' ? shift @args : undef;
        @args = ( [ splice @args, 0, 3 ], @args ? [@args] : () );
        unshift @args, $s if defined $s;
        my $name = $base . ( $format eq 'f>' ? '_f32' : q{} );
        my $got  = Math::RiceMath::Orbit->can($name)->(@args);
        my @got  = ref $got ? @{$got} : ($got);
        is( [ map { unpack 'H*',    pack $format,             $_ } @got ],
            [ map { sprintf '%0*s', $format eq 'f>' ? 8 : 16, $_ } split /,/xms, $output ],
            "$name direct Rust bits"
        );
        $count{$name}++;
    }
    return;
}

sub check_coverage {
    for my $name ( sort keys %wanted ) {
        is( $count{$name}, 2, "$name has two distinct valid inputs" );
    }
    return;

}

sub check_errors {

    # Given invalid C inputs, when called, then the exception preserves every detail field.
    for my $case (
        [ 'norm', [undef], 260, 'a', 'the pointer is null', 'NullPointer', 'null_pointer' ],
        [   'radius_at_true', [ -1, 0.1, 0 ],
            257,            'p', 'must be finite and greater than 0',
            'InvalidInput', 'invalid_input'
        ],
        [   'mean_longitude_from_true', [ 'NaN', 0, 0 ],
            257,                        'f',
            'must be finite',           'InvalidInput',
            'invalid_input'
        ],
        [   'lambert',      [ [ 1, 0, 0 ], [ 0, 1, 0 ], 1, 1, 2 ],
            1281,           'direction', 'must be 0 (prograde) or 1 (retrograde)',
            'InvalidInput', 'invalid_input'
        ],
        [   'universal_anomaly', [ -1, 0, 1, 1, 1 ],
            257,            'r0', 'must be finite and greater than 0',
            'InvalidInput', 'invalid_input'
        ],
        )
    {
        my ( $base, $args, $status, $field, $reason, $class, $kind ) = @{$case};
        for my $suffix ( q{}, '_f32' ) {
            my $e = dies( sub { Math::RiceMath::Orbit->can( $base . $suffix )->( @{$args} ) } );
            isa_ok( $e, [ 'Math::RiceMath::Orbit::Error::' . $class ] );
            is( [ $e->status, $e->kind,      $e->kind_name, $e->field, $e->reason, $e->position ],
                [ $status,    $status & 255, $kind, $field, $reason, int( $status / 256 ) - 1 ],
                'C error details'
            );
            is( [ $e->expected, $e->found, $e->index, $e->expected_value, $e->found_value ],
                [ (undef) x 5 ],
                'unset numeric details'
            );
        }
    }
    return;
}
replay_orbits();
replay_vectors();
check_coverage();
check_errors();
my $module = $INC{'Math/RiceMath/Orbit.pm'};
open my $pod, '<', $module or croak "Cannot open $module: $!";
my $text = do { local $/ = undef; <$pod> };
close $pod or croak "Cannot close $module: $!";

for my $name (@Math::RiceMath::Orbit::EXPORT_OK) {
    like( $text, qr/^=item[^\n]*\b\Q$name\E\(/xms, "$name has POD" );
}
done_testing();
1;
